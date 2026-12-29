// tests/tool_commands.rs v2.0.0
// 单一二进制工具命令端到端测试：--version/--help/validate/check-version/build-patch。

use antigravity_cn::TOOL_VERSION;
use serde_json::Value;
use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn run(args: &[&str]) -> (Option<i32>, String, String) {
    let exe = env!("CARGO_BIN_EXE_agcn");
    let output = Command::new(exe)
        .args(args)
        .output()
        .expect("运行 agcn 失败");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn version_and_help_outputs() {
    let (code, stdout, _) = run(&["--version"]);
    assert_eq!(code, Some(0));
    assert_eq!(stdout.trim(), TOOL_VERSION);
    let (code, stdout, _) = run(&["--help"]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("用法：agcn <command> [options]"));
    assert!(stdout.contains("build-patch"));
    let (code, stdout, _) = run(&[]);
    assert_eq!(code, Some(0));
    assert!(stdout.contains("--mode <minimal|full>"));
}

#[test]
fn validate_command_passes_and_prints_counts() {
    let root_arg = root().to_string_lossy().into_owned();
    let (code, stdout, stderr) = run(&["validate", "--root", &root_arg]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("本地化词库校验通过"));
    assert!(stdout.contains("renderer-extra: 197 条"));
    assert!(stdout.contains("main: 270 条"));
    assert!(stdout.contains("glossary: 30 个术语"));
    assert!(stdout.contains("候选总数 293"));
}

#[test]
fn check_version_command_passes_for_current_repo() {
    let root_arg = root().to_string_lossy().into_owned();
    let (code, stdout, stderr) = run(&["check-version", "--root", &root_arg]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains(&format!("版本一致性检查通过：v{TOOL_VERSION}")));
}

#[test]
fn build_patch_command_outputs_report_and_source_zip() {
    let root_arg = root().to_string_lossy().into_owned();
    let (code, stdout, stderr) = run(&["build-patch", "--root", &root_arg]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("补丁构建验证通过"));
    assert!(stdout.contains("生命周期：minimal/full"));
    let report_path = root().join("dist").join("build-report.json");
    let report: Value =
        serde_json::from_str(&std::fs::read_to_string(&report_path).expect("读取构建报告失败"))
            .expect("构建报告应为合法 JSON");
    assert_eq!(report["toolVersion"], TOOL_VERSION);
    assert_eq!(report["fixtureOnly"], true);
    assert_eq!(
        report["modes"]["minimal"]["patchedSha256"]
            .as_str()
            .unwrap()
            .len(),
        64
    );
    assert!(report["modes"]["full"]["jsFilesChecked"].as_u64().unwrap() > 0);
    assert_eq!(report["lifecycle"]["minimal"]["status"], "patched");
    assert_eq!(report["lifecycle"]["full"]["modifiedFiles"], 9);
    assert!(report["generatedAt"].as_str().unwrap().ends_with('Z'));
    let zip_path = root()
        .join("dist")
        .join(format!("antigravity-cn-v{TOOL_VERSION}-source.zip"));
    let zip_data = std::fs::read(&zip_path).expect("读取源码 zip 失败");
    assert!(zip_data.starts_with(b"PK\x03\x04"));
}
