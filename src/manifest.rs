// src/manifest.rs v2.0.1
// 补丁清单（manifest）读写与结构校验；清单固定存放于安装目录之外的工具数据目录。

use crate::atomic::atomic_write_file;
use crate::errors::{io_failed, verify_failed, PatchError};
use crate::manifest_validate::validate_manifest_value;
use crate::time::iso8601_now;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;

pub const MANIFEST_SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub schema: u32,
    pub tool_version: String,
    pub mode: String,
    pub app_version: String,
    pub original_sha256: String,
    pub patched_sha256: String,
    pub backup_sha256: String,
    pub backup_file: String,
    pub modified_files: Vec<String>,
    pub baseline_id: String,
    pub from_version: Option<String>,
    #[serde(default)]
    pub config_keys_changed: Vec<String>,
    pub patched_at: String,
}

#[derive(Debug, Clone)]
pub enum ManifestState {
    Missing,
    Invalid(String),
    Ok(Box<Manifest>),
}

pub fn read_manifest_state(manifest_file: &std::path::Path) -> ManifestState {
    let raw = match fs::read_to_string(manifest_file) {
        Ok(raw) => raw,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return ManifestState::Missing,
        Err(_) => return ManifestState::Invalid("无法读取补丁清单".to_string()),
    };
    let parsed: Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(_) => return ManifestState::Invalid("补丁清单不是有效 JSON 或结构无效".to_string()),
    };
    match validate_manifest_value(&parsed) {
        Ok(manifest) => ManifestState::Ok(Box::new(manifest)),
        Err(message) => ManifestState::Invalid(message),
    }
}

pub fn validate_manifest(manifest: &Manifest) -> Result<(), PatchError> {
    let value = serde_json::to_value(manifest)
        .map_err(|err| verify_failed(format!("补丁清单无效：{err}")))?;
    validate_manifest_value(&value)
        .map(|_| ())
        .map_err(verify_failed)
}

pub fn write_manifest_atomic(
    manifest_file: &std::path::Path,
    manifest: &Manifest,
) -> Result<(), PatchError> {
    let value = serde_json::to_value(manifest)
        .map_err(|err| verify_failed(format!("补丁清单无效：{err}")))?;
    validate_manifest_value(&value).map_err(verify_failed)?;
    let text = format!(
        "{}\n",
        serde_json::to_string_pretty(&value)
            .map_err(|err| verify_failed(format!("补丁清单序列化失败：{err}")))?
    );
    atomic_write_file(manifest_file, text.as_bytes())
        .map_err(|err| io_failed(format!("无法写入补丁清单：{err}")))
}

#[allow(clippy::too_many_arguments)]
pub fn build_manifest(
    tool_version: &str,
    mode: &str,
    app_version: &str,
    original_sha256: &str,
    patched_sha256: &str,
    backup_sha256: &str,
    modified_files: &[String],
    baseline_id: &str,
    from_version: Option<String>,
) -> Manifest {
    let mut files = modified_files.to_vec();
    files.sort();
    Manifest {
        schema: MANIFEST_SCHEMA,
        tool_version: tool_version.to_string(),
        mode: mode.to_string(),
        app_version: app_version.to_string(),
        original_sha256: original_sha256.to_string(),
        patched_sha256: patched_sha256.to_string(),
        backup_sha256: backup_sha256.to_string(),
        backup_file: "backup/app.asar".to_string(),
        modified_files: files,
        baseline_id: baseline_id.to_string(),
        from_version,
        config_keys_changed: Vec::new(),
        patched_at: iso8601_now(),
    }
}
