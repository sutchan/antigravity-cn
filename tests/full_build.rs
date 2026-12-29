// tests/full_build.rs v2.0.0
// full 模式构建与生命周期测试：主进程锚点注入、模块产物、沙箱安装/幂等/卸载还原与不兼容拒绝。

mod common;

use antigravity_cn::asar::{parse_asar, read_entry};
use antigravity_cn::baseline::{load_baseline_file, Anchors, BaselineSpec};
use antigravity_cn::errors::{ExitCode, PatchError};
use antigravity_cn::fixtures::{main_template, make_default_asar, ANCHOR_EARLY, ANCHOR_SETUP};
use antigravity_cn::hash::{sha256_buffer, sha256_file};
use antigravity_cn::inject_build::{
    build_main_shell_script, build_patched_asar, inject_main_shell,
};
use antigravity_cn::inspect::{run_diagnose, run_status};
use antigravity_cn::install::{run_install, InstallDeps};
use antigravity_cn::js_sanity::check_js_balance;
use antigravity_cn::locale::embedded_runtime;
use antigravity_cn::logger::Logger;
use antigravity_cn::paths::{get_data_paths, get_install_paths};
use antigravity_cn::process_check::ProcessLister;
use antigravity_cn::uninstall::{run_uninstall, UninstallDeps};
use common::*;
use std::fs;

fn fixture_anchors() -> Anchors {
    Anchors {
        main_js_setup_call: ANCHOR_SETUP.to_string(),
        main_js_early_hook: Some(ANCHOR_EARLY.to_string()),
        preload_web_frame: Some("webFrame".to_string()),
    }
}

fn read_text(buffer: &[u8], rel: &str) -> String {
    let parsed = parse_asar(buffer).unwrap();
    String::from_utf8_lossy(read_entry(buffer, &parsed, rel).unwrap()).into_owned()
}

#[test]
fn main_process_template_markers_and_scripts_balance() {
    let runtime = embedded_runtime();
    assert_eq!(
        runtime.main_js.matches("/*__AGCN_MAIN_PAIRS__*/[]").count(),
        1
    );
    assert!(runtime.main_menu_js.contains("setApplicationMenu"));
    assert!(runtime.main_shell_js.contains("translateDataUrl"));
    let built = build_main_shell_script(&runtime).expect("构建壳层脚本失败");
    assert!(!built.contains("/*__AGCN_"));
    assert!(built.contains("\"未找到二进制文件\""));
    check_js_balance(&built).expect("壳层脚本应结构合法");
    check_js_balance(runtime.main_menu_js).expect("main-menu 应结构合法");
    check_js_balance(runtime.main_shell_js).expect("main-shell 应结构合法");
}

#[test]
fn inject_main_shell_inserts_hooks_and_rejects_missing_duplicate_or_injected() {
    let anchors = fixture_anchors();
    let template = main_template();
    let injected = inject_main_shell(&template, &anchors).expect("注入失败");
    assert_eq!(injected.matches("agcn: L2 主进程壳层装载").count(), 1);
    assert_eq!(injected.matches("agcn: L2 菜单本地化应用").count(), 1);
    assert!(injected.find("install();").unwrap() > injected.find(ANCHOR_EARLY).unwrap());
    assert!(injected.find("applyMenu();").unwrap() > injected.find(ANCHOR_SETUP).unwrap());
    check_js_balance(&injected).expect("注入后主进程脚本应结构合法");

    let err = inject_main_shell("function x() {}\n", &anchors).expect_err("缺锚点应拒绝");
    assert!(err.message.contains("锚点缺失或重复"));
    let duplicated = format!("{template}{ANCHOR_SETUP}\n");
    let err = inject_main_shell(&duplicated, &anchors).expect_err("重复锚点应拒绝");
    assert!(err.message.contains("锚点缺失或重复"));
    let err = inject_main_shell(&injected, &anchors).expect_err("已注入应拒绝");
    assert!(err.message.contains("拒绝重复补丁"));
    let no_early = Anchors {
        main_js_setup_call: ANCHOR_SETUP.to_string(),
        main_js_early_hook: None,
        preload_web_frame: None,
    };
    let err = inject_main_shell(&template, &no_early).expect_err("缺早期锚点应拒绝");
    assert!(err.message.contains("缺少主进程壳层注入锚点"));
}

#[test]
fn minimal_build_keeps_main_and_adds_no_main_modules() {
    let original = make_default_asar("2.43.1");
    let parsed = parse_asar(&original).unwrap();
    let out = build_patched_asar(&original, &parsed, "minimal", &fixture_anchors()).unwrap();
    assert_eq!(read_text(&out, "dist/main.js"), main_template());
    let parsed_out = parse_asar(&out).unwrap();
    assert!(parsed_out.header["files"]["dist"]["files"]
        .get("agy-i18n-main.js")
        .is_none());
}

#[test]
fn full_build_writes_hooks_modules_and_localized_literals() {
    let original = make_default_asar("2.43.1");
    let parsed = parse_asar(&original).unwrap();
    let out = build_patched_asar(&original, &parsed, "full", &fixture_anchors()).unwrap();
    let main_text = read_text(&out, "dist/main.js");
    assert_eq!(main_text.matches("agcn: L2 主进程壳层装载").count(), 1);
    assert_eq!(main_text.matches("agcn: L2 菜单本地化应用").count(), 1);
    check_js_balance(&main_text).expect("主进程脚本应结构合法");
    for rel in [
        "dist/agy-i18n-main.js",
        "dist/agy-i18n-main-menu.js",
        "dist/agy-i18n-main-shell.js",
    ] {
        let text = read_text(&out, rel);
        assert!(!text.contains("/*__AGCN_"), "{rel} 残留构建标记");
        check_js_balance(&text).expect("模块脚本应结构合法");
    }
    let tray_text = read_text(&out, "dist/computer/computerTray.js");
    assert!(
        tray_text.contains("'智能体需要您的确认'") && tray_text.contains("'智能体需要您的授权'")
    );
    assert!(!tray_text.contains("An agent needs your"));
    let controller_text = read_text(&out, "dist/computer/desktopTrayController.js");
    for zh in ["需要确认", "需要权限", "由您控制", "正在工作"] {
        assert!(controller_text.contains(zh), "缺少译文：{zh}");
    }
}

#[test]
fn full_mode_sandbox_lifecycle() {
    let sandbox = Sandbox::new("full-build");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline_path = write_baseline(
        &sandbox,
        "baseline.json",
        &full_baseline(&original, "full-test-2.43.1"),
    );
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let logger = Logger::null();
    let deps = InstallDeps {
        list_processes: Some(lister_ref),
        ..Default::default()
    };

    let installed = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "full",
        "2.0.0",
        &logger,
        &deps,
    )
    .unwrap();
    assert_eq!(installed.status, "patched");
    assert_eq!(installed.manifest.mode, "full");
    assert_eq!(
        installed.manifest.modified_files,
        vec![
            "dist/agy-i18n-core.js",
            "dist/agy-i18n-main-menu.js",
            "dist/agy-i18n-main-shell.js",
            "dist/agy-i18n-main.js",
            "dist/agy-i18n-translator.js",
            "dist/computer/computerTray.js",
            "dist/computer/desktopTrayController.js",
            "dist/main.js",
            "dist/preload.js",
        ]
    );
    let patched_hash = sha256_file(&asar_path).unwrap();
    assert_eq!(patched_hash, installed.manifest.patched_sha256);
    let buf = fs::read(&asar_path).unwrap();
    let main_text = read_text(&buf, "dist/main.js");
    assert!(main_text.contains("require(\"./agy-i18n-main.js\").install();"));
    assert!(main_text.contains("require(\"./agy-i18n-main.js\").applyMenu();"));
    assert!(read_text(&buf, "dist/agy-i18n-main.js").contains("\"未找到二进制文件\""));

    let again = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "full",
        "2.0.0",
        &logger,
        &deps,
    )
    .unwrap();
    assert_eq!(again.status, "already-patched");
    assert_eq!(sha256_file(&asar_path).unwrap(), patched_hash);
    assert_eq!(run_status(&install_paths, &data_paths).status, "patched");
    let diagnose = run_diagnose(
        &install_paths,
        &data_paths,
        &BaselineSpec::File(baseline_path.clone()),
        "2.0.0",
        lister_ref,
    )
    .unwrap();
    assert!(diagnose.anchors_ok);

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
}

#[test]
fn full_mode_rejects_incompatible_version_and_missing_anchor_with_zero_write() {
    let sandbox = Sandbox::new("full-build-reject");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline_value = full_baseline(&original, "full-test-2.43.1");
    let baseline_path = write_baseline(&sandbox, "baseline.json", &baseline_value);
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let deps = InstallDeps {
        list_processes: Some(lister_ref),
        ..Default::default()
    };
    let before = sha256_file(&asar_path).unwrap();

    let mut wrong = baseline_value.clone();
    wrong["supportedVersionPattern"] = serde_json::json!("^9\\.9\\.9$");
    let wrong_path = write_baseline(&sandbox, "baseline-wrong.json", &wrong);
    let wrong_baseline = load_baseline_file(&wrong_path).unwrap();
    let err = run_install(
        &install_paths,
        &data_paths,
        &wrong_baseline,
        "full",
        "2.0.0",
        &Logger::null(),
        &deps,
    )
    .expect_err("不兼容版本应拒绝");
    assert_eq!(err.exit_code, ExitCode::Incompatible);
    assert_eq!(sha256_file(&asar_path).unwrap(), before);

    let mut old = baseline_value.clone();
    old["anchors"] =
        serde_json::json!({ "mainJsSetupCall": ANCHOR_SETUP, "preloadWebFrame": "webFrame" });
    let old_path = write_baseline(&sandbox, "baseline-old.json", &old);
    let old_baseline = load_baseline_file(&old_path).unwrap();
    let err = run_install(
        &install_paths,
        &data_paths,
        &old_baseline,
        "full",
        "2.0.0",
        &Logger::null(),
        &deps,
    )
    .expect_err("缺壳层锚点应拒绝");
    assert_eq!(err.exit_code, ExitCode::Incompatible);
    assert!(err.message.contains("壳层锚点"));
    assert_eq!(sha256_file(&asar_path).unwrap(), before);
    let _ = baseline_path;
}

#[test]
fn minimal_install_keeps_main_and_mode_switch_requires_uninstall() {
    let sandbox = Sandbox::new("full-build-switch");
    let original = default_original();
    let asar_path = write_asar(&sandbox, &original);
    let baseline_value = full_baseline(&original, "full-test-2.43.1");
    let baseline_path = write_baseline(&sandbox, "baseline.json", &baseline_value);
    let baseline = load_baseline_file(&baseline_path).unwrap();
    let install_paths = get_install_paths(&sandbox.path("install"));
    let data_paths = get_data_paths(&sandbox.path("data"));
    let lister: fn() -> Result<Vec<String>, PatchError> = no_running;
    let lister_ref: &ProcessLister = &lister;
    let deps = InstallDeps {
        list_processes: Some(lister_ref),
        ..Default::default()
    };

    let installed = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "minimal",
        "2.0.0",
        &Logger::null(),
        &deps,
    )
    .unwrap();
    assert_eq!(installed.manifest.mode, "minimal");
    let buf = fs::read(&asar_path).unwrap();
    assert_eq!(read_text(&buf, "dist/main.js"), main_template());
    let parsed = parse_asar(&buf).unwrap();
    assert!(parsed.header["files"]["dist"]["files"]
        .get("agy-i18n-main.js")
        .is_none());
    let switch_err = run_install(
        &install_paths,
        &data_paths,
        &baseline,
        "full",
        "2.0.0",
        &Logger::null(),
        &deps,
    )
    .expect_err("模式切换应提示先卸载");
    assert_eq!(switch_err.exit_code, ExitCode::Usage);
    assert!(switch_err
        .message
        .contains("请先卸载后再以 --mode full 安装"));
    assert_eq!(
        sha256_file(&asar_path).unwrap(),
        installed.manifest.patched_sha256
    );
    let removed = run_uninstall(
        &install_paths,
        &data_paths,
        &Logger::null(),
        &UninstallDeps {
            list_processes: Some(lister_ref),
        },
    )
    .unwrap();
    assert_eq!(removed.status, "restored");
}
