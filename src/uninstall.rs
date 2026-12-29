// src/uninstall.rs v2.0.0
// 卸载还原与更新后清理：仅当当前哈希等于 patchedSha256 才还原；否则区分「已是原版」「应用已更新」「未知改动」三种情况。

use crate::asar::{parse_asar, read_asar_package_version};
use crate::atomic::{atomic_write_file, read_file_if_exists, remove_file_if_exists};
use crate::errors::{io_failed, not_installed, verify_failed, PatchError};
use crate::hash::{sha256_buffer, sha256_file};
use crate::logger::Logger;
use crate::manifest::{read_manifest_state, ManifestState};
use crate::paths::{DataPaths, InstallPaths};
use crate::process_check::{assert_app_not_running, list_running_app_processes, ProcessLister};
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::path::Path;

#[derive(Default)]
pub struct UninstallDeps<'a> {
    pub list_processes: Option<&'a ProcessLister>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UninstallResult {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app_version: Option<String>,
}

fn read_asar_version(asar_path: &Path) -> Option<String> {
    let buffer = fs::read(asar_path).ok()?;
    let parsed = parse_asar(&buffer).ok()?;
    read_asar_package_version(&buffer, &parsed)
}

fn cleanup_stale(
    data_paths: &DataPaths,
    logger: &Logger,
    current_hash: &str,
    reason: &str,
) -> UninstallResult {
    // 应用已更新或 asar 已是原版：只清理过期清单与备份，禁止用旧备份覆盖当前文件
    remove_file_if_exists(&data_paths.manifest_file);
    remove_file_if_exists(&data_paths.backup_file);
    logger.info(
        "uninstall",
        &format!("cleanup-only（{reason}）：不覆盖当前 app.asar"),
        Some(&json!({ "currentSha256": current_hash })),
    );
    UninstallResult {
        status: "cleanup-only".to_string(),
        reason: Some(reason.to_string()),
        current_sha256: Some(current_hash.to_string()),
        sha256: None,
        app_version: None,
    }
}

pub fn run_uninstall(
    install_paths: &InstallPaths,
    data_paths: &DataPaths,
    logger: &Logger,
    deps: &UninstallDeps,
) -> Result<UninstallResult, PatchError> {
    let default_lister: fn() -> Result<Vec<String>, PatchError> = list_running_app_processes;
    let lister: &ProcessLister = match deps.list_processes {
        Some(lister) => lister,
        None => &default_lister,
    };

    let manifest_state = read_manifest_state(&data_paths.manifest_file);
    let manifest = match manifest_state {
        ManifestState::Missing => return Err(not_installed("未检测到补丁清单，无需卸载")),
        ManifestState::Invalid(_) => {
            // 清单损坏无法校验备份与补丁状态：拒绝卸载并保留现场，避免误删唯一备份
            return Err(verify_failed(
                "补丁清单损坏，无法安全卸载；已保留备份与清单，未做任何写入",
            ));
        }
        ManifestState::Ok(manifest) => manifest,
    };
    let current_hash = sha256_file(&install_paths.asar_path)
        .map_err(|err| io_failed(format!("无法读取 app.asar 哈希：{err}")))?;
    assert_app_not_running(lister)?;

    if manifest.patched_sha256 != current_hash {
        if current_hash == manifest.original_sha256 {
            return Ok(cleanup_stale(
                data_paths,
                logger,
                &current_hash,
                "already-original",
            ));
        }
        let current_version = read_asar_version(&install_paths.asar_path);
        if let Some(version) = &current_version {
            if *version != manifest.app_version {
                return Ok(cleanup_stale(
                    data_paths,
                    logger,
                    &current_hash,
                    "app-updated",
                ));
            }
        }
        let shown = current_version.as_deref().unwrap_or("未知");
        return Err(verify_failed(format!(
            "app.asar 哈希与清单记录不一致（版本 {shown}），无法判定来源；已保留备份与清单，未做任何写入"
        )));
    }

    let backup = read_file_if_exists(&data_paths.backup_file)
        .map_err(|err| io_failed(format!("无法读取备份文件：{err}")))?
        .ok_or_else(|| verify_failed("备份文件缺失，拒绝还原"))?;
    if sha256_buffer(&backup) != manifest.backup_sha256 {
        return Err(verify_failed("备份哈希与清单不一致，拒绝还原"));
    }

    let patched_backup = fs::read(&install_paths.asar_path)
        .map_err(|err| io_failed(format!("无法读取当前 app.asar：{err}")))?;
    atomic_write_file(&install_paths.asar_path, &backup)
        .map_err(|err| io_failed(format!("无法写入 app.asar：{err}")))?;
    let restored_hash = sha256_file(&install_paths.asar_path)
        .map_err(|err| io_failed(format!("无法校验还原后哈希：{err}")))?;
    if restored_hash != manifest.original_sha256 {
        let _ = atomic_write_file(&install_paths.asar_path, &patched_backup);
        return Err(verify_failed("还原后哈希与原版不一致，已回滚到补丁状态"));
    }
    remove_file_if_exists(&data_paths.manifest_file);
    remove_file_if_exists(&data_paths.backup_file);
    logger.info(
        "uninstall",
        "restored：还原后哈希与原版一致",
        Some(&json!({ "sha256": restored_hash })),
    );
    Ok(UninstallResult {
        status: "restored".to_string(),
        reason: None,
        current_sha256: None,
        sha256: Some(restored_hash),
        app_version: Some(manifest.app_version),
    })
}
