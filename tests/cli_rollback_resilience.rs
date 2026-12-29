// tests/cli_rollback_resilience.rs v2.0.0
// 回滚步骤容错测试：单步回滚失败不阻断后续步骤，其余现场仍被恢复并记录失败明细。

mod common;

use antigravity_cn::atomic::{atomic_write_file, remove_file_if_exists};
use antigravity_cn::baseline::load_baseline_file;
use antigravity_cn::errors::ExitCode;
use antigravity_cn::hash::sha256_file;
use antigravity_cn::install::{run_install, InstallDeps};
use antigravity_cn::logger::Logger;
use antigravity_cn::paths::{get_data_paths, get_install_paths};
use antigravity_cn::process_check::ProcessLister;
use common::*;
use std::cell::Cell;
use std::fs;
use std::path::Path;

#[test]
fn backup_cleanup_failure_still_restores_asar_and_logs_failure() {
    let sandbox = Sandbox::new("cli-resilience");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let original_hash = sha256_file(&asar_path).unwrap();
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "resilience-test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let backup_file = data_paths.backup_file.clone();
    let log_file = data_paths.log_file.clone();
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
    let failing_remove = |target: &Path| -> Result<(), String> {
        if target == backup_file {
            // 模拟回滚第一步（清理本次新建的备份）失败，后续 asar 还原不应被阻断
            return Err("simulated backup cleanup failure".to_string());
        }
        remove_file_if_exists(target);
        Ok(())
    };
    let err = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &Logger::new(log_file.clone()),
        &InstallDeps {
            list_processes: Some(lister_ref),
            atomic_write: Some(&fake_write),
            remove_if_exists: Some(&failing_remove),
        },
    )
    .expect_err("应触发哈希校验失败");
    assert_eq!(err.exit_code, ExitCode::VerifyFailed);
    assert!(err.message.contains("补丁后哈希校验失败"));
    assert_eq!(sha256_file(&asar_path).unwrap(), original_hash);
    assert!(!data_paths.manifest_file.exists());
    let log_text = fs::read_to_string(&log_file).unwrap_or_default();
    assert!(log_text.contains("回滚步骤失败：backup"));
    assert!(log_text.contains("simulated backup cleanup failure"));
}
