// tests/cli_rollback.rs v2.0.0
// 安装回滚与配置键保护集成测试（T-PAT-08/09）：注入原子写入故障验证自动回滚，确认不触碰用户配置。

mod common;

use antigravity_cn::atomic::atomic_write_file;
use antigravity_cn::baseline::load_baseline_file;
use antigravity_cn::errors::ExitCode;
use antigravity_cn::hash::{sha256_buffer, sha256_file};
use antigravity_cn::install::{run_install, InstallDeps};
use antigravity_cn::logger::Logger;
use antigravity_cn::paths::{get_data_paths, get_install_paths};
use antigravity_cn::process_check::ProcessLister;
use common::*;
use std::cell::Cell;
use std::fs;
use std::path::Path;

fn leftover_temp_files(sandbox: &Sandbox) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let resources = sandbox.path("install/resources");
    if let Ok(entries) = fs::read_dir(&resources) {
        for entry in entries.flatten() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    let backup_dir = sandbox.path("data/backup");
    if let Ok(entries) = fs::read_dir(&backup_dir) {
        for entry in entries.flatten() {
            names.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    names
        .into_iter()
        .filter(|name| name.contains("agcn-tmp"))
        .collect()
}

#[test]
fn corrupted_patch_write_triggers_rollback_to_original() {
    let sandbox = Sandbox::new("cli-rollback-patch");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let original_hash = sha256_file(&asar_path).unwrap();
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "rollback-test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;

    let corrupted = Cell::new(false);
    let fake_write = |target: &Path, data: &[u8]| -> std::io::Result<()> {
        if !corrupted.get() && target == asar_path {
            corrupted.set(true);
            return atomic_write_file(target, b"corrupted-patch");
        }
        atomic_write_file(target, data)
    };
    let err = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &Logger::null(),
        &InstallDeps {
            list_processes: Some(lister_ref),
            atomic_write: Some(&fake_write),
            remove_if_exists: None,
        },
    )
    .expect_err("应触发哈希校验失败");
    assert_eq!(err.exit_code, ExitCode::VerifyFailed);
    assert!(err.message.contains("补丁后哈希校验失败"));
    assert_eq!(sha256_file(&asar_path).unwrap(), original_hash);
    assert!(!data_paths.backup_file.exists());
    assert!(!data_paths.manifest_file.exists());
    assert!(leftover_temp_files(&sandbox).is_empty());

    let ok = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &Logger::null(),
        &InstallDeps {
            list_processes: Some(lister_ref),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(ok.status, "patched");
    let removed = antigravity_cn::uninstall::run_uninstall(
        &install_paths,
        &data_paths,
        &Logger::null(),
        &antigravity_cn::uninstall::UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .unwrap();
    assert_eq!(removed.status, "restored");
    assert_eq!(sha256_file(&asar_path).unwrap(), original_hash);
}

#[test]
fn corrupted_backup_write_refuses_and_rolls_back() {
    let sandbox = Sandbox::new("cli-rollback-backup");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let original_hash = sha256_file(&asar_path).unwrap();
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "rollback-test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let backup_file = data_paths.backup_file.clone();
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;

    let corrupted = Cell::new(false);
    let fake_write = |target: &Path, data: &[u8]| -> std::io::Result<()> {
        if !corrupted.get() && target == backup_file {
            corrupted.set(true);
            return atomic_write_file(target, b"corrupted-backup");
        }
        atomic_write_file(target, data)
    };
    let err = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &Logger::null(),
        &InstallDeps {
            list_processes: Some(lister_ref),
            atomic_write: Some(&fake_write),
            remove_if_exists: None,
        },
    )
    .expect_err("应触发备份哈希失败");
    assert_eq!(err.exit_code, ExitCode::VerifyFailed);
    assert!(
        err.message.contains("备份哈希校验失败") || err.message.contains("备份哈希与清单不一致")
    );
    assert_eq!(sha256_file(&asar_path).unwrap(), original_hash);
    assert!(!backup_file.exists());
    assert!(!data_paths.manifest_file.exists());
    assert!(leftover_temp_files(&sandbox).is_empty());
}

#[test]
fn install_and_uninstall_do_not_touch_user_storage_config() {
    let sandbox = Sandbox::new("cli-config");
    let original = default_original();
    write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "rollback-test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let storage_path = sandbox.path("AppData/Antigravity/app_storage.json");
    fs::create_dir_all(storage_path.parent().unwrap()).unwrap();
    let sentinel = b"{\n  \"agy.locale\": \"en\",\n  \"custom.keep\": true\n}\n";
    fs::write(&storage_path, sentinel).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let installed = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &Logger::null(),
        &InstallDeps {
            list_processes: Some(lister_ref),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(installed.manifest.config_keys_changed.is_empty());
    assert_eq!(sha256_file(&storage_path).unwrap(), sha256_buffer(sentinel));
    antigravity_cn::uninstall::run_uninstall(
        &install_paths,
        &data_paths,
        &Logger::null(),
        &antigravity_cn::uninstall::UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .unwrap();
    assert_eq!(sha256_file(&storage_path).unwrap(), sha256_buffer(sentinel));
}
