// src/paths.rs v2.0.0
// 默认安装目录、工具数据目录与用户路径解析（与旧版 CLI 目录约定保持一致）。

use crate::errors::{internal_error, usage_error, PatchError};
use std::env;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct InstallPaths {
    pub install_dir: PathBuf,
    pub resources_dir: PathBuf,
    pub asar_path: PathBuf,
    pub unpacked_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct DataPaths {
    pub data_dir: PathBuf,
    pub backup_dir: PathBuf,
    pub backup_file: PathBuf,
    pub manifest_file: PathBuf,
    pub log_dir: PathBuf,
    pub log_file: PathBuf,
}

fn home_dir() -> PathBuf {
    // Windows 优先 USERPROFILE，其余平台优先 HOME
    if cfg!(windows) {
        if let Ok(profile) = env::var("USERPROFILE") {
            if !profile.is_empty() {
                return PathBuf::from(profile);
            }
        }
    }
    if let Ok(home) = env::var("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home);
        }
    }
    env::temp_dir()
}

fn local_app_data() -> PathBuf {
    env::var("LOCALAPPDATA")
        .ok()
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join("AppData").join("Local"))
}

pub fn get_default_install_dir() -> PathBuf {
    if cfg!(windows) {
        local_app_data().join("Programs").join("antigravity")
    } else {
        home_dir().join(".local").join("share").join("antigravity")
    }
}

pub fn get_default_data_dir() -> PathBuf {
    if cfg!(windows) {
        local_app_data().join("antigravity-cn")
    } else {
        home_dir().join(".antigravity-cn")
    }
}

pub fn resolve_user_path(input: Option<&str>, fallback: &Path) -> Result<PathBuf, PatchError> {
    let raw = match input {
        Some(value) if !value.is_empty() => value,
        _ => return Ok(fallback.to_path_buf()),
    };
    if raw.contains('\0') {
        return Err(usage_error("路径参数无效"));
    }
    let path = Path::new(raw);
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    let cwd =
        env::current_dir().map_err(|err| internal_error(format!("无法获取当前目录：{err}")))?;
    Ok(cwd.join(path))
}

pub fn get_install_paths(install_dir: &Path) -> InstallPaths {
    let resources_dir = install_dir.join("resources");
    InstallPaths {
        install_dir: install_dir.to_path_buf(),
        asar_path: resources_dir.join("app.asar"),
        unpacked_dir: resources_dir.join("app.asar.unpacked"),
        resources_dir,
    }
}

pub fn get_data_paths(data_dir: &Path) -> DataPaths {
    let backup_dir = data_dir.join("backup");
    let log_dir = data_dir.join("logs");
    DataPaths {
        backup_file: backup_dir.join("app.asar"),
        manifest_file: data_dir.join("manifest.json"),
        log_file: log_dir.join("patch.log"),
        data_dir: data_dir.to_path_buf(),
        backup_dir,
        log_dir,
    }
}
