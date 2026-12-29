// src/install.rs v2.0.1
// 安装/重打编排：版本与哈希校验、备份、原子写入、失败回滚与清单更新（支持 minimal/full）。
// 任何校验失败都必须零写入，不触碰真实安装目录外的用户数据。

use crate::asar::parse_asar;
use crate::atomic::{atomic_write_file, read_file_if_exists};
use crate::baseline::{assert_version_supported, matches_baseline_asar, Baseline};
use crate::errors::{incompatible, io_failed, usage_error, verify_failed, PatchError};
use crate::hash::{sha256_buffer, sha256_file};
use crate::inject_build::build_patched_asar;
use crate::install_rollback::{write_with_rollback, WriteContext};
use crate::install_validate::{assert_anchor, read_app_version};
pub use crate::install_validate::{FULL_FILES, MINIMAL_FILES};
use crate::logger::Logger;
use crate::manifest::{build_manifest, read_manifest_state, Manifest, ManifestState};
use crate::paths::{DataPaths, InstallPaths};
use crate::process_check::{assert_app_not_running, list_running_app_processes, ProcessLister};
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::Path;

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
    let default_remove: &RemoveFn<'_> = &|path| match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(format!("无法删除 {}：{err}", path.display())),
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
