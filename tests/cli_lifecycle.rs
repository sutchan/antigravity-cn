// tests/cli_lifecycle.rs v2.0.0
// 补丁生命周期集成测试：全部在 .tmp/ 沙箱样本上执行，绝不触碰真实安装目录与用户数据。

mod common;

use antigravity_cn::asar::{parse_asar, read_entry};
use antigravity_cn::baseline::{load_baseline_file, BaselineSpec};
use antigravity_cn::errors::ExitCode;
use antigravity_cn::hash::{sha256_buffer, sha256_file};
use antigravity_cn::inspect::{run_diagnose, run_status};
use antigravity_cn::install::{run_install, InstallDeps};
use antigravity_cn::logger::Logger;
use antigravity_cn::paths::{get_data_paths, get_install_paths};
use antigravity_cn::process_check::ProcessLister;
use antigravity_cn::uninstall::{run_uninstall, UninstallDeps};
use common::*;
use std::fs;

#[test]
fn install_writes_patch_backup_manifest_and_expands_markers() {
    let sandbox = Sandbox::new("cli-lifecycle");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).expect("加载基线失败");
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let logger = Logger::new(data_paths.log_file.clone());

    let result = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &logger,
        &InstallDeps {
            list_processes: Some(lister_ref),
            ..Default::default()
        },
    )
    .expect("安装失败");
    assert_eq!(result.status, "patched");
    assert_eq!(result.manifest.original_sha256, sha256_buffer(&original));
    let patched_hash = sha256_file(&asar_path).expect("计算哈希失败");
    assert_eq!(patched_hash, result.manifest.patched_sha256);
    let buf = fs::read(&asar_path).expect("读取 asar 失败");
    let parsed = parse_asar(&buf).expect("解析 asar 失败");
    let preload =
        String::from_utf8_lossy(read_entry(&buf, &parsed, "dist/preload.js").unwrap()).into_owned();
    assert!(preload.contains("agcn: L1/L3 注入装载"));
    let core = String::from_utf8_lossy(read_entry(&buf, &parsed, "dist/agy-i18n-core.js").unwrap())
        .into_owned();
    assert!(core.contains("[\"System Settings\",\"系统设置\"]"));
    assert!(core.contains("enable-i18n"));
    assert!(!core.contains("/*__AGCN_"));
    assert!(!read_entry(&buf, &parsed, "dist/agy-i18n-translator.js")
        .unwrap()
        .is_empty());
    let backup_path = data_paths.backup_file.clone();
    assert_eq!(sha256_file(&backup_path).unwrap(), sha256_buffer(&original));
}

#[test]
fn reinstall_is_already_patched_and_zero_write() {
    let sandbox = Sandbox::new("cli-lifecycle-idem");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline = minimal_baseline(&original, "test-2.43.1");
    let baseline_path = write_baseline(&sandbox, "baseline.json", &baseline);
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let logger = Logger::null();
    let deps = InstallDeps {
        list_processes: Some(lister_ref),
        ..Default::default()
    };
    let first = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &logger,
        &deps,
    )
    .unwrap();
    let patched_hash = sha256_file(&asar_path).unwrap();
    assert_eq!(first.manifest.patched_sha256, patched_hash);
    let second = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &logger,
        &deps,
    )
    .unwrap();
    assert_eq!(second.status, "already-patched");
    assert_eq!(sha256_file(&asar_path).unwrap(), patched_hash);
}

#[test]
fn diagnose_reports_anchors_ok_for_pristine_asar() {
    let sandbox = Sandbox::new("cli-lifecycle-pristine");
    let original = default_original();
    write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "test-2.43.1"),
    );
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let diagnose = run_diagnose(
        &install_paths,
        &data_paths,
        &BaselineSpec::File(baseline_path),
        "2.0.0",
        lister_ref,
    )
    .unwrap();
    assert_eq!(diagnose.status.status.status, "not-installed");
    assert_eq!(diagnose.detected_version.as_deref(), Some("2.43.1"));
    assert!(
        diagnose.anchors_ok,
        "原版 preload 含 webFrame 锚点应判定正常"
    );
}

#[test]
fn status_and_diagnose_report_real_state() {
    let sandbox = Sandbox::new("cli-lifecycle-status");
    let original = default_original();
    write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let logger = Logger::null();
    run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &logger,
        &InstallDeps {
            list_processes: Some(lister_ref),
            ..Default::default()
        },
    )
    .unwrap();
    let status = run_status(&install_paths, &data_paths);
    assert_eq!(status.status, "patched");
    assert!(status.backup_intact);
    let diagnose = run_diagnose(
        &install_paths,
        &data_paths,
        &BaselineSpec::File(baseline_path.clone()),
        "2.0.0",
        lister_ref,
    )
    .unwrap();
    assert!(diagnose.baseline_exists);
    assert_eq!(diagnose.detected_version.as_deref(), Some("2.43.1"));
    assert!(diagnose.anchors_ok);
}

#[test]
fn uninstall_restores_byte_identical_and_second_uninstall_is_not_installed() {
    let sandbox = Sandbox::new("cli-lifecycle-uninstall");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let logger = Logger::null();
    run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &logger,
        &InstallDeps {
            list_processes: Some(lister_ref),
            ..Default::default()
        },
    )
    .unwrap();
    let removed = run_uninstall(
        &install_paths,
        &data_paths,
        &logger,
        &UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .unwrap();
    assert_eq!(removed.status, "restored");
    assert_eq!(sha256_file(&asar_path).unwrap(), sha256_buffer(&original));
    assert!(!data_paths.manifest_file.exists());
    let second = run_uninstall(
        &install_paths,
        &data_paths,
        &logger,
        &UninstallDeps {
            list_processes: Some(lister_ref),
        },
    );
    assert_eq!(
        second.expect_err("应返回错误").exit_code,
        ExitCode::NotInstalled
    );
}

#[test]
fn uninstall_after_app_update_cleans_only_and_preserves_new_asar() {
    let sandbox = Sandbox::new("cli-lifecycle-update");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &minimal_baseline(&original, "test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let logger = Logger::null();
    run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &logger,
        &InstallDeps {
            list_processes: Some(lister_ref),
            ..Default::default()
        },
    )
    .unwrap();
    let updated = antigravity_cn::fixtures::make_asar(
        "2.43.2",
        &antigravity_cn::fixtures::main_template(),
        &[],
    );
    fs::write(&asar_path, &updated).unwrap();
    let removed = run_uninstall(
        &install_paths,
        &data_paths,
        &logger,
        &UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .unwrap();
    assert_eq!(removed.status, "cleanup-only");
    assert_eq!(removed.reason.as_deref(), Some("app-updated"));
    assert_eq!(sha256_file(&asar_path).unwrap(), sha256_buffer(&updated));
}

#[test]
fn incompatible_version_is_rejected_with_zero_write() {
    let sandbox = Sandbox::new("cli-lifecycle-incompatible");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let mut baseline_value = minimal_baseline(&original, "test-2.43.1");
    baseline_value["supportedVersionPattern"] = serde_json::json!("^9\\.9\\.9$");
    let baseline_path = write_baseline(&sandbox, "baseline-wrong.json", &baseline_value);
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, antigravity_cn::errors::PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let before = sha256_file(&asar_path).unwrap();
    let err = run_install(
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
    .expect_err("不兼容版本应失败");
    assert_eq!(err.exit_code, ExitCode::Incompatible);
    assert_eq!(sha256_file(&asar_path).unwrap(), before);
}
