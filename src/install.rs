// src/install.rs v2.0.0
// 安装/重打编排：版本与哈希校验、备份、原子写入、失败回滚与清单更新（支持 minimal/full）。
// 任何校验失败都必须零写入，不触碰真实安装目录外的用户数据。

use crate::asar::{parse_asar, read_asar_package_version, read_entry, ParsedAsar};
use crate::atomic::{atomic_write_file, read_file_if_exists, remove_file_if_exists};
use crate::baseline::{assert_version_supported, matches_baseline_asar, Anchors, Baseline};
use crate::errors::{incompatible, io_failed, usage_error, verify_failed, PatchError};
use crate::hash::{sha256_buffer, sha256_file};
use crate::inject_build::build_patched_asar;
use crate::logger::Logger;
use crate::manifest::{
    build_manifest, read_manifest_state, write_manifest_atomic, Manifest, ManifestState,
};
use crate::paths::{DataPaths, InstallPaths};
use crate::process_check::{assert_app_not_running, list_running_app_processes, ProcessLister};
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

pub const MINIMAL_FILES: [&str; 3] = [
    "dist/preload.js",
    "dist/agy-i18n-translator.js",
    "dist/agy-i18n-core.js",
];
pub const FULL_FILES: [&str; 9] = [
    "dist/preload.js",
    "dist/agy-i18n-translator.js",
    "dist/agy-i18n-core.js",
    "dist/main.js",
    "dist/agy-i18n-main.js",
    "dist/agy-i18n-main-menu.js",
    "dist/agy-i18n-main-shell.js",
    "dist/computer/computerTray.js",
    "dist/computer/desktopTrayController.js",
];

pub type AtomicWriteFn<'a> = dyn Fn(&Path, &[u8]) -> std::io::Result<()> + 'a;
pub type RemoveFn<'a> = dyn Fn(&Path) -> Result<(), String> + 'a;

#[derive(Default)]
pub struct InstallDeps<'a> {
    pub list_processes: Option<&'a ProcessLister>,
    pub atomic_write: Option<&'a AtomicWriteFn<'a>>,
    pub remove_if_exists: Option<&'a RemoveFn<'a>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallResult {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
    pub manifest: Manifest,
}

fn read_app_version(asar_buffer: &[u8], parsed: &ParsedAsar) -> Result<String, PatchError> {
    // 缺少 package.json 时按不兼容处理，不猜测版本
    read_asar_package_version(asar_buffer, parsed)
        .ok_or_else(|| incompatible("app.asar 中缺少可识别的 package.json 版本，未做任何写入"))
}

fn count_occurrences(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        0
    } else {
        text.matches(needle).count()
    }
}

fn assert_anchor(
    asar_buffer: &[u8],
    parsed: &ParsedAsar,
    anchors: &Anchors,
    mode: &str,
) -> Result<(), PatchError> {
    let main = read_entry(asar_buffer, parsed, "dist/main.js")?;
    let main = String::from_utf8_lossy(main);
    let setup_anchor = anchors.main_js_setup_call.as_str();
    if mode == "full" {
        if setup_anchor.is_empty() || count_occurrences(&main, setup_anchor) != 1 {
            return Err(incompatible("主进程菜单锚点缺失或重复，未做任何写入"));
        }
        let early_ok = anchors
            .main_js_early_hook
            .as_deref()
            .filter(|anchor| !anchor.is_empty())
            .map(|anchor| count_occurrences(&main, anchor) == 1)
            .unwrap_or(false);
        if !early_ok {
            return Err(incompatible("主进程壳层锚点缺失或重复，未做任何写入"));
        }
        return Ok(());
    }
    if setup_anchor.is_empty() || !main.contains(setup_anchor) {
        return Err(incompatible("主进程锚点缺失，未做任何写入"));
    }
    Ok(())
}

struct WriteContext<'a> {
    install_paths: &'a InstallPaths,
    data_paths: &'a DataPaths,
    atomic_write: &'a AtomicWriteFn<'a>,
    remove_if_exists: &'a RemoveFn<'a>,
}

impl WriteContext<'_> {
    fn write(&self, target: &Path, data: &[u8]) -> Result<(), PatchError> {
        (self.atomic_write)(target, data)
            .map_err(|err| io_failed(format!("写入失败（{}）：{err}", target.display())))
    }
}

fn run_rollback(
    ctx: &WriteContext,
    original: &[u8],
    old_backup: Option<&[u8]>,
    old_manifest: Option<&[u8]>,
    logger: &Logger,
) -> Vec<Value> {
    // 每个回滚步骤独立执行：前一步失败不阻断后续步骤，失败明细由调用方返回
    let mut failures: Vec<Value> = Vec::new();
    let mut attempt = |name: &str, run: &dyn Fn() -> Result<(), PatchError>| {
        if let Err(err) = run() {
            failures.push(json!({ "step": name, "error": err.message }));
            logger.error(
                "rollback",
                &format!("回滚步骤失败：{name}"),
                Some(&json!({ "step": name, "error": err.message })),
            );
        }
    };
    attempt("backup", &|| match old_backup {
        Some(data) => ctx.write(&ctx.data_paths.backup_file, data),
        None => (ctx.remove_if_exists)(&ctx.data_paths.backup_file)
            .map_err(|msg| PatchError::new(crate::errors::ExitCode::Internal, msg)),
    });
    attempt("asar", &|| {
        ctx.write(&ctx.install_paths.asar_path, original)
    });
    attempt("manifest", &|| match old_manifest {
        Some(data) => ctx.write(&ctx.data_paths.manifest_file, data),
        None => (ctx.remove_if_exists)(&ctx.data_paths.manifest_file)
            .map_err(|msg| PatchError::new(crate::errors::ExitCode::Internal, msg)),
    });
    failures
}

#[allow(clippy::too_many_arguments)]
fn write_with_rollback(
    ctx: &WriteContext,
    asar_buffer: &[u8],
    patched_buffer: &[u8],
    manifest: &Manifest,
    old_backup: Option<&[u8]>,
    old_manifest: Option<&[u8]>,
    logger: &Logger,
) -> Result<Manifest, PatchError> {
    let result = (|| -> Result<Manifest, PatchError> {
        ctx.write(&ctx.data_paths.backup_file, asar_buffer)?;
        let backup_hash = sha256_file(&ctx.data_paths.backup_file)
            .map_err(|err| io_failed(format!("无法校验备份哈希：{err}")))?;
        if backup_hash != sha256_buffer(asar_buffer) {
            return Err(verify_failed("备份哈希校验失败"));
        }
        ctx.write(&ctx.install_paths.asar_path, patched_buffer)?;
        let patched_hash = sha256_file(&ctx.install_paths.asar_path)
            .map_err(|err| io_failed(format!("无法校验补丁后哈希：{err}")))?;
        if patched_hash != sha256_buffer(patched_buffer) {
            return Err(verify_failed("补丁后哈希校验失败"));
        }
        let final_manifest = Manifest {
            backup_sha256: backup_hash,
            patched_sha256: patched_hash,
            ..manifest.clone()
        };
        write_manifest_atomic(&ctx.data_paths.manifest_file, &final_manifest)?;
        Ok(final_manifest)
    })();
    match result {
        Ok(final_manifest) => Ok(final_manifest),
        Err(err) => {
            let failures = run_rollback(ctx, asar_buffer, old_backup, old_manifest, logger);
            if !failures.is_empty() {
                logger.error(
                    "rollback",
                    "回滚步骤存在失败，请检查备份与权限",
                    Some(&json!({ "failures": failures })),
                );
            }
            Err(err)
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn run_install(
    install_paths: &InstallPaths,
    data_paths: &DataPaths,
    baseline: &Baseline,
    mode: &str,
    tool_version: &str,
    logger: &Logger,
    deps: &InstallDeps<'_>,
) -> Result<InstallResult, PatchError> {
    let default_lister: fn() -> Result<Vec<String>, PatchError> = list_running_app_processes;
    let lister: &ProcessLister = match deps.list_processes {
        Some(lister) => lister,
        None => &default_lister,
    };
    let default_atomic: &AtomicWriteFn<'_> = &|path, data| atomic_write_file(path, data);
    let default_remove: &RemoveFn<'_> = &|path| {
        remove_file_if_exists(path);
        Ok(())
    };
    let atomic_write: &AtomicWriteFn<'_> = deps.atomic_write.unwrap_or(default_atomic);
    let remove_if_exists: &RemoveFn<'_> = deps.remove_if_exists.unwrap_or(default_remove);

    let current_hash = sha256_file(&install_paths.asar_path)
        .map_err(|err| io_failed(format!("无法读取 app.asar 哈希：{err}")))?;
    let manifest_state = read_manifest_state(&data_paths.manifest_file);
    let old_manifest = match &manifest_state {
        ManifestState::Ok(manifest) => Some(manifest.as_ref().clone()),
        _ => None,
    };
    let manifest_invalid = matches!(manifest_state, ManifestState::Invalid(_));
    if let ManifestState::Invalid(error) = &manifest_state {
        // 清单损坏时降级为未安装处理：asar 为基线版本则直接重建清单，否则在下方哈希校验拒绝
        logger.warn(
            "install",
            "补丁清单损坏，按未安装处理",
            Some(&json!({ "error": error })),
        );
    }
    if let Some(old) = &old_manifest {
        if old.patched_sha256 == current_hash {
            if old.mode != mode {
                return Err(usage_error(format!(
                    "当前已安装 {} 模式补丁，请先卸载后再以 --mode {} 安装，未做任何写入",
                    old.mode, mode
                )));
            }
            logger.info(
                "install",
                "already-patched：零写入",
                Some(&json!({ "sha256": current_hash })),
            );
            return Ok(InstallResult {
                status: "already-patched".to_string(),
                sha256: Some(current_hash),
                app_version: None,
                manifest: old.clone(),
            });
        }
    }

    let asar_buffer = fs::read(&install_paths.asar_path)
        .map_err(|err| verify_failed(format!("无法解析 app.asar：{err}")))?;
    let parsed = parse_asar(&asar_buffer)?;
    let app_version = read_app_version(&asar_buffer, &parsed)?;
    assert_version_supported(baseline, &app_version)?;
    assert_anchor(&asar_buffer, &parsed, &baseline.anchors, mode)?;

    let repatch = old_manifest.is_some();
    if !repatch && !matches_baseline_asar(baseline, &current_hash) {
        if manifest_invalid {
            return Err(verify_failed(
                "补丁清单损坏且 app.asar 与适配基线不一致，无法自动恢复，未做任何写入",
            )
            .with_details(json!({ "sha256": current_hash })));
        }
        return Err(incompatible("app.asar 哈希与适配基线不一致，未做任何写入")
            .with_details(json!({ "sha256": current_hash })));
    }
    assert_app_not_running(lister)?;

    let patched_buffer = build_patched_asar(&asar_buffer, &parsed, mode, &baseline.anchors)?;
    let modified_files: Vec<String> = if mode == "full" {
        FULL_FILES.iter().map(|s| s.to_string()).collect()
    } else {
        MINIMAL_FILES.iter().map(|s| s.to_string()).collect()
    };
    let manifest = build_manifest(
        tool_version,
        mode,
        &app_version,
        &current_hash,
        &sha256_buffer(&patched_buffer),
        &current_hash,
        &modified_files,
        &baseline.baseline_id,
        if repatch {
            old_manifest.as_ref().map(|old| old.app_version.clone())
        } else {
            None
        },
    );
    let old_backup =
        read_file_if_exists(&data_paths.backup_file).map_err(|err| io_failed(format!("{err}")))?;
    let old_manifest_raw = read_file_if_exists(&data_paths.manifest_file)
        .map_err(|err| io_failed(format!("{err}")))?;
    let ctx = WriteContext {
        install_paths,
        data_paths,
        atomic_write,
        remove_if_exists,
    };
    let final_manifest = write_with_rollback(
        &ctx,
        &asar_buffer,
        &patched_buffer,
        &manifest,
        old_backup.as_deref(),
        old_manifest_raw.as_deref(),
        logger,
    )?;
    logger.info(
        "install",
        if repatch {
            "repatch-after-update 完成"
        } else {
            "patched 完成"
        },
        Some(&json!({ "appVersion": app_version, "sha256": final_manifest.patched_sha256 })),
    );
    Ok(InstallResult {
        status: if repatch {
            "repatch-after-update".to_string()
        } else {
            "patched".to_string()
        },
        sha256: None,
        app_version: Some(app_version),
        manifest: final_manifest,
    })
}
