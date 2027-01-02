// tests/cli_hardening.rs v2.0.0
// CLI 加固集成测试：卸载状态区分、清单 JSON 损坏降级、--json 错误输出格式与子进程退出码。

mod common;

use antigravity_cn::atomic::atomic_write_file;
use antigravity_cn::baseline::load_baseline_file;
use antigravity_cn::cli::format_cli_error;
use antigravity_cn::errors::{verify_failed, ExitCode, PatchError};
use antigravity_cn::hash::{sha256_buffer, sha256_file};
use antigravity_cn::inspect::run_status;
use antigravity_cn::install::{run_install, InstallDeps};
use antigravity_cn::logger::Logger;
use antigravity_cn::manifest::read_manifest_state;
use antigravity_cn::paths::{get_data_paths, get_install_paths};
use antigravity_cn::process_check::ProcessLister;
use antigravity_cn::uninstall::{run_uninstall, UninstallDeps};
use common::*;
use std::fs;
use std::process::Command;

fn installed_sandbox(prefix: &str) -> (Sandbox, Vec<u8>, std::path::PathBuf) {
    let sandbox = Sandbox::new(prefix);
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "hardening-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    run_install(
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
    (sandbox, original, asar_path)
}

#[test]
fn uninstall_when_asar_is_original_cleans_manifest_and_backup() {
    let (sandbox, original, asar_path) = installed_sandbox("hardening-original");
    atomic_write_file(&asar_path, &original).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let result = run_uninstall(
        &install_paths,
        &data_paths,
        &Logger::null(),
        &UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .unwrap();
    assert_eq!(result.status, "cleanup-only");
    assert_eq!(result.reason.as_deref(), Some("already-original"));
    assert!(!data_paths.manifest_file.exists());
    assert!(!data_paths.backup_file.exists());
    assert_eq!(sha256_file(&asar_path).unwrap(), sha256_buffer(&original));
}

#[test]
fn uninstall_same_version_tampered_asar_refuses_and_keeps_backup() {
    let (sandbox, _original, asar_path) = installed_sandbox("hardening-unknown");
    let mut tampered = fs::read(&asar_path).unwrap();
    tampered.extend_from_slice(b"tamper");
    fs::write(&asar_path, &tampered).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let err = run_uninstall(
        &install_paths,
        &data_paths,
        &Logger::null(),
        &UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .expect_err("篡改后应拒绝卸载");
    assert_eq!(err.exit_code, ExitCode::VerifyFailed);
    assert!(err.message.contains("无法判定来源"));
    assert!(data_paths.manifest_file.exists());
    assert!(data_paths.backup_file.exists());
    assert_eq!(sha256_file(&asar_path).unwrap(), sha256_buffer(&tampered));
}

#[test]
fn corrupt_manifest_reports_manifest_invalid_without_crash() {
    let (sandbox, _original, _asar_path) = installed_sandbox("hardening-manifest");
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    fs::write(&data_paths.manifest_file, "{broken json").unwrap();
    let status = run_status(&install_paths, &data_paths);
    assert_eq!(status.status, "manifest-invalid");
    assert_eq!(
        status.manifest_error.as_deref(),
        Some("补丁清单不是有效 JSON 或结构无效")
    );
}

#[test]
fn corrupt_manifest_refuses_uninstall_and_install_can_rebuild_on_original_asar() {
    let (sandbox, original, asar_path) = installed_sandbox("hardening-manifest-ops");
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    fs::write(&data_paths.manifest_file, "{\"schema\":1").unwrap();
    let lister: fn() -> Result<Vec<String>, PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let refused = run_uninstall(
        &install_paths,
        &data_paths,
        &Logger::null(),
        &UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .expect_err("损坏清单应拒绝卸载");
    assert_eq!(refused.exit_code, ExitCode::VerifyFailed);
    assert!(refused.message.contains("补丁清单损坏，无法安全卸载"));
    assert!(data_paths.backup_file.exists());

    atomic_write_file(&asar_path, &original).unwrap();
    let baseline_path = sandbox.path("baseline.json");
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let reinstalled = run_install(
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
    assert_eq!(reinstalled.status, "patched");
    match read_manifest_state(&data_paths.manifest_file) {
        antigravity_cn::manifest::ManifestState::Ok(manifest) => assert_eq!(manifest.schema, 1),
        _ => panic!("清单应重建为有效状态"),
    }
}

#[test]
fn format_cli_error_json_and_text() {
    let err = verify_failed("boom");
    let parsed: serde_json::Value =
        serde_json::from_str(&format_cli_error(&err, true)).expect("错误 JSON 应可解析");
    assert_eq!(parsed["error"]["exitCode"], 12);
    assert_eq!(parsed["error"]["message"], "boom");
    assert_eq!(format_cli_error(&err, false), "错误：boom");
    let internal = PatchError::new(ExitCode::Internal, "boom");
    let parsed_internal: serde_json::Value =
        serde_json::from_str(&format_cli_error(&internal, true)).unwrap();
    assert_eq!(parsed_internal["error"]["exitCode"], 2);
    assert!(parsed_internal["error"]["message"]
        .as_str()
        .unwrap()
        .contains("内部错误：boom"));
}

#[test]
fn binary_writes_json_error_to_stderr_in_json_mode() {
    let sandbox = Sandbox::new("hardening-json");
    let original = default_original();
    write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "hardening-2.43.1"),
    );
    let exe = env!("CARGO_BIN_EXE_agcn");
    let output = Command::new(exe)
        .args([
            "uninstall",
            "--install-dir",
            &sandbox.path("install").to_string_lossy(),
            "--data-dir",
            &sandbox.path("data").to_string_lossy(),
            "--baseline",
            &baseline_path.to_string_lossy(),
            "--json",
        ])
        .output()
        .expect("运行 agcn 失败");
    assert_eq!(output.status.code(), Some(14));
    let stderr: serde_json::Value =
        serde_json::from_slice(&output.stderr).expect("stderr 应为 JSON");
    assert_eq!(stderr["error"]["exitCode"], 14);
    assert!(stderr["error"]["message"]
        .as_str()
        .unwrap()
        .contains("未检测到补丁清单"));
    assert!(output.stdout.is_empty());
}

#[test]
fn unknown_command_and_missing_option_value_exit_with_usage_code() {
    let exe = env!("CARGO_BIN_EXE_agcn");
    let unknown = Command::new(exe)
        .arg("bogus")
        .output()
        .expect("运行 agcn 失败");
    assert_eq!(unknown.status.code(), Some(1), "未知命令应按 Usage 退出");
    let stderr = String::from_utf8_lossy(&unknown.stderr);
    assert!(
        stderr.contains("未知命令") || stderr.contains("bogus"),
        "未知命令应给出可读错误：{stderr}"
    );

    let missing = Command::new(exe)
        .args(["install", "--mode"])
        .output()
        .expect("运行 agcn 失败");
    assert_eq!(missing.status.code(), Some(1), "缺参数值应按 Usage 退出");
    assert!(String::from_utf8_lossy(&missing.stderr).contains("缺少参数值"));
}
