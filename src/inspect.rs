// src/inspect.rs v2.0.1
// 只读状态查询与诊断：不修改安装目录、备份与清单，输出经脱敏的路径/哈希/版本信息。

use crate::asar::{parse_asar, read_asar_package_version, read_entry};
use crate::atomic::read_file_if_exists;
use crate::baseline::BaselineSpec;
use crate::errors::{io_failed, PatchError};
use crate::hash::{sha256_buffer, sha256_file, short_hash};
use crate::logger::redact_paths;
use crate::manifest::{read_manifest_state, ManifestState};
use crate::paths::{DataPaths, InstallPaths};
use crate::process_check::ProcessLister;
use serde::Serialize;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusResult {
    pub status: String,
    pub asar_exists: bool,
    pub current_sha256: Option<String>,
    pub app_version: Option<String>,
    pub tool_version: Option<String>,
    pub mode: Option<String>,
    pub baseline_id: Option<String>,
    pub patched_sha256: Option<String>,
    pub backup_intact: bool,
    pub patched_at: Option<String>,
    pub manifest_error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnoseStatus {
    #[serde(flatten)]
    pub status: StatusResult,
    pub current_sha256_short: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosePaths {
    pub install_dir: String,
    pub asar_path: String,
    pub data_dir: String,
    pub backup_file: String,
    pub manifest_file: String,
    pub log_file: String,
    pub baseline_file: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnoseResult {
    pub tool_version: String,
    pub platform: String,
    pub paths: DiagnosePaths,
    pub baseline_exists: bool,
    pub baseline_info: Value,
    pub detected_version: Option<String>,
    pub anchors_ok: bool,
    pub running_processes: Vec<String>,
    pub status: DiagnoseStatus,
}

fn exists(file: &Path) -> bool {
    file.is_file()
}

pub fn run_status(install_paths: &InstallPaths, data_paths: &DataPaths) -> StatusResult {
    let manifest_state = read_manifest_state(&data_paths.manifest_file);
    let (manifest, manifest_error) = match manifest_state {
        ManifestState::Ok(manifest) => (Some(*manifest), None),
        ManifestState::Invalid(error) => (None, Some(error)),
        ManifestState::Missing => (None, None),
    };
    let asar_exists = exists(&install_paths.asar_path);
    let current_sha256 = if asar_exists {
        sha256_file(&install_paths.asar_path).ok()
    } else {
        None
    };
    let backup_sha256 = read_file_if_exists(&data_paths.backup_file)
        .ok()
        .flatten()
        .map(|data| sha256_buffer(&data));
    let mut status = "not-installed".to_string();
    if manifest_error.is_some() {
        status = "manifest-invalid".to_string();
    } else if let Some(manifest) = &manifest {
        if current_sha256.as_deref() == Some(manifest.patched_sha256.as_str()) {
            status = "patched".to_string();
        } else {
            status = "cleanup-only".to_string();
        }
    }
    let backup_intact = manifest
        .as_ref()
        .map(|m| backup_sha256.as_deref() == Some(m.backup_sha256.as_str()))
        .unwrap_or(false);
    StatusResult {
        status,
        asar_exists,
        current_sha256,
        app_version: manifest.as_ref().map(|m| m.app_version.clone()),
        tool_version: manifest.as_ref().map(|m| m.tool_version.clone()),
        mode: manifest.as_ref().map(|m| m.mode.clone()),
        baseline_id: manifest.as_ref().map(|m| m.baseline_id.clone()),
        patched_sha256: manifest.as_ref().map(|m| m.patched_sha256.clone()),
        backup_intact,
        patched_at: manifest.as_ref().map(|m| m.patched_at.clone()),
        manifest_error,
    }
}

fn inspect_asar(asar_path: &Path, mode: Option<&str>) -> (Option<String>, bool) {
    let Ok(buffer) = fs::read(asar_path) else {
        return (None, false);
    };
    let Ok(parsed) = parse_asar(&buffer) else {
        return (None, false);
    };
    let detected = read_asar_package_version(&buffer, &parsed);
    let preload = read_entry(&buffer, &parsed, "dist/preload.js")
        .map(|raw| String::from_utf8_lossy(raw).into_owned())
        .unwrap_or_default();
    // 原版应用以 webFrame 锚点判定可注入；已安装时额外校验补丁特征标记完整性
    let has_anchor = preload.contains("webFrame");
    let has_marker = preload.contains("agcn: L1/L3 注入装载");
    let mut anchors_ok = has_anchor && (mode.is_none() || has_marker);
    if anchors_ok && mode == Some("full") {
        anchors_ok = read_entry(&buffer, &parsed, "dist/main.js")
            .map(|raw| {
                let text = String::from_utf8_lossy(raw);
                text.contains("agcn: L2 主进程壳层装载") && text.contains("agcn: L2 菜单本地化应用")
            })
            .unwrap_or(false);
    }
    (detected, anchors_ok)
}

pub fn run_diagnose(
    install_paths: &InstallPaths,
    data_paths: &DataPaths,
    baseline_spec: &BaselineSpec,
    tool_version: &str,
    lister: &ProcessLister,
) -> Result<DiagnoseResult, PatchError> {
    let status = run_status(install_paths, data_paths);
    let baseline_exists = baseline_spec.exists();
    let baseline_info = if baseline_exists {
        match baseline_spec.load() {
            Ok(baseline) => json!({
                "baselineId": baseline.baseline_id,
                "appVersion": baseline.app_version,
                "supportedVersionPattern": baseline.supported_version_pattern,
            }),
            Err(err) => json!({ "error": err.message }),
        }
    } else {
        Value::Null
    };
    let (detected_version, anchors_ok) = if status.asar_exists {
        inspect_asar(&install_paths.asar_path, status.mode.as_deref())
    } else {
        (None, false)
    };
    let running = lister()?;
    let current_sha256_short = status.current_sha256.as_deref().map(short_hash);
    Ok(DiagnoseResult {
        tool_version: tool_version.to_string(),
        platform: std::env::consts::OS.to_string(),
        paths: DiagnosePaths {
            install_dir: redact_paths(&install_paths.install_dir.to_string_lossy()),
            asar_path: redact_paths(&install_paths.asar_path.to_string_lossy()),
            data_dir: redact_paths(&data_paths.data_dir.to_string_lossy()),
            backup_file: redact_paths(&data_paths.backup_file.to_string_lossy()),
            manifest_file: redact_paths(&data_paths.manifest_file.to_string_lossy()),
            log_file: redact_paths(&data_paths.log_file.to_string_lossy()),
            baseline_file: redact_paths(&baseline_spec.label()),
        },
        baseline_exists,
        baseline_info,
        detected_version,
        anchors_ok,
        running_processes: running,
        status: DiagnoseStatus {
            status,
            current_sha256_short,
        },
    })
}

pub fn diagnose_json(result: &DiagnoseResult) -> Result<Value, PatchError> {
    serde_json::to_value(result).map_err(|err| io_failed(format!("诊断结果序列化失败：{err}")))
}
