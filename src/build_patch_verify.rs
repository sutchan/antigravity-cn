// src/build_patch_verify.rs v2.0.1
// 合成夹具生命周期验证：安装 / 状态 / 诊断 / 幂等 / 卸载逐字节还原。

use crate::baseline::{load_baseline_file, Baseline};
use crate::errors::{internal_error, PatchError};
use crate::hash::{sha256_buffer, sha256_file};
use crate::inspect::{run_diagnose, run_status};
use crate::install::{run_install, InstallDeps};
use crate::paths::{get_data_paths, get_install_paths};
use crate::process_check::ProcessLister;
use crate::uninstall::{run_uninstall, UninstallDeps};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn verify_lifecycle(
    sandbox_dir: &Path,
    baseline: &Baseline,
    original: &[u8],
    tool_version: &str,
) -> Result<Value, PatchError> {
    let install_dir = sandbox_dir.join("install");
    let data_dir = sandbox_dir.join("data");
    let asar_path = install_dir.join("resources").join("app.asar");
    fs::create_dir_all(asar_path.parent().unwrap_or(sandbox_dir))
        .map_err(|err| internal_error(format!("无法创建沙箱目录：{err}")))?;
    let fixture_baseline = json!({
        "schema": 1,
        "baselineId": baseline.baseline_id,
        "appVersion": baseline.app_version,
        "supportedVersionPattern": baseline.supported_version_pattern,
        "asar": { "sha256": sha256_buffer(original), "size": original.len() },
        "anchors": {
            "mainJsSetupCall": baseline.anchors.main_js_setup_call,
            "mainJsEarlyHook": baseline.anchors.main_js_early_hook,
        },
    });
    let baseline_file: PathBuf = sandbox_dir.join("baseline.json");
    let baseline_text = serde_json::to_string_pretty(&fixture_baseline)
        .map_err(|err| internal_error(format!("基线序列化失败：{err}")))?;
    fs::write(&baseline_file, format!("{baseline_text}\n"))
        .map_err(|err| internal_error(format!("无法写入沙箱基线：{err}")))?;
    let fixture_loaded = load_baseline_file(&baseline_file)?;

    let lister: fn() -> Result<Vec<String>, PatchError> = || Ok(Vec::new());
    let lister_ref: &ProcessLister = &lister;
    let install_deps = InstallDeps {
        list_processes: Some(lister_ref),
        ..Default::default()
    };
    let uninstall_deps = UninstallDeps {
        list_processes: Some(lister_ref),
    };
    let logger = crate::logger::Logger::null();

    let mut results = BTreeMap::new();
    for mode in ["minimal", "full"] {
        let _ = fs::remove_dir_all(&data_dir);
        fs::write(&asar_path, original)
            .map_err(|err| internal_error(format!("无法写入沙箱 asar：{err}")))?;
        let install_paths = get_install_paths(&install_dir);
        let data_paths = get_data_paths(&data_dir);
        let installed = run_install(
            &install_paths,
            &data_paths,
            &fixture_loaded,
            mode,
            tool_version,
            &logger,
            &install_deps,
        )?;
        if installed.status != "patched" {
            return Err(internal_error(format!(
                "{mode} 安装状态异常：{}",
                installed.status
            )));
        }
        if installed.manifest.tool_version != tool_version {
            return Err(internal_error(format!("{mode} 清单 toolVersion 不一致")));
        }
        if installed.manifest.mode != mode {
            return Err(internal_error(format!("{mode} 清单 mode 不一致")));
        }
        let patched_hash = sha256_file(&asar_path)
            .map_err(|err| internal_error(format!("无法计算补丁哈希：{err}")))?;
        if patched_hash != installed.manifest.patched_sha256 {
            return Err(internal_error(format!("{mode} 补丁哈希与清单不一致")));
        }
        let status = run_status(&install_paths, &data_paths);
        if status.status != "patched" {
            return Err(internal_error(format!(
                "{mode} status 异常：{}",
                status.status
            )));
        }
        let baseline_spec = crate::baseline::BaselineSpec::File(baseline_file.clone());
        let diagnose = run_diagnose(
            &install_paths,
            &data_paths,
            &baseline_spec,
            tool_version,
            lister_ref,
        )?;
        if !diagnose.anchors_ok {
            return Err(internal_error(format!("{mode} diagnose 锚点检查失败")));
        }
        let again = run_install(
            &install_paths,
            &data_paths,
            &fixture_loaded,
            mode,
            tool_version,
            &logger,
            &install_deps,
        )?;
        if again.status != "already-patched" {
            return Err(internal_error(format!(
                "{mode} 重复安装状态异常：{}",
                again.status
            )));
        }
        if sha256_file(&asar_path).map_err(|err| internal_error(format!("{err}")))? != patched_hash
        {
            return Err(internal_error(format!("{mode} 重复安装不应写入")));
        }
        let removed = run_uninstall(&install_paths, &data_paths, &logger, &uninstall_deps)?;
        if removed.status != "restored" {
            return Err(internal_error(format!(
                "{mode} 卸载状态异常：{}",
                removed.status
            )));
        }
        let restored_hash = sha256_file(&asar_path)
            .map_err(|err| internal_error(format!("无法计算还原哈希：{err}")))?;
        if restored_hash != sha256_buffer(original) {
            return Err(internal_error(format!("{mode} 卸载还原哈希不一致")));
        }
        results.insert(
            mode.to_string(),
            json!({
                "status": installed.status,
                "modifiedFiles": installed.manifest.modified_files.len(),
                "patchedSha256": patched_hash,
                "restoredSha256": restored_hash,
                "steps": ["install", "status", "diagnose", "already-patched", "uninstall"],
            }),
        );
    }
    Ok(Value::Object(results.into_iter().collect()))
}
