// tests/maintenance_scripts.rs v2.0.5
// 维护脚本与 CI 门禁的静态契约：保证脚本存在、关键行为未被删改，
// 且工作流确实调用了它们（防止门禁被无声降级）。

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    fs::read_to_string(Path::new(rel)).unwrap_or_else(|e| panic!("读取 {rel} 失败：{e}"))
}

#[test]
fn official_version_script_keeps_offline_selftest() {
    let script = read("scripts/check-official-version.mjs");
    assert!(
        script.contains("--selftest"),
        "巡检脚本缺少 --selftest 离线自检入口"
    );
    assert!(
        script.contains("--html"),
        "巡检脚本缺少 --html 离线解析入口"
    );
    assert!(
        script.contains("data-hub-latest-version"),
        "巡检脚本未解析官方下载页的版本徽章"
    );
    assert!(
        script.contains("antigravity-hub"),
        "巡检脚本未解析下载链接里的 antigravity-hub/<版本> 路径"
    );
    assert!(
        script.contains("baseline-"),
        "巡检脚本未读取 manifests/baseline-*.json 基线"
    );
}

#[test]
fn pre_release_script_stays_read_only() {
    let script = read("scripts/pre-release.mjs");
    assert!(
        script.contains("--ci"),
        "发布前核对脚本缺少 CI 模式（跳过 release exe）"
    );
    assert!(
        script.contains("不可撤回"),
        "发布前核对脚本未提示 tag 发布不可撤回"
    );
    for forbidden in ["execSync", "child_process"] {
        assert!(
            !script.contains(forbidden),
            "发布前核对脚本不应执行外部命令（发现 {forbidden}）"
        );
    }
    assert!(
        script.contains("checkTagPointsAtHead"),
        "发布前核对脚本缺少 tag 一致性核对（防止把 tag 打到错误提交）"
    );
    assert!(
        script.contains("zlib.inflateSync"),
        "附注 tag 需用内置 zlib 解引用（不执行 git 命令）"
    );
    assert!(
        script.contains("同版本不可重发"),
        "tag 已存在时必须提示同版本不可重发"
    );
}

#[test]
fn pre_release_detects_source_zip_drift() {
    let script = read("scripts/pre-release.mjs");
    assert!(
        script.contains("checkSourceZipDrift"),
        "发布前核对未接入源码包漂移检测"
    );
    let drift = read("scripts/source-zip-drift.mjs");
    assert!(
        drift.contains("0x06054b50"),
        "漂移检测未解析 zip 中央目录结尾"
    );
    for dir in ["'docs'", "'scripts'", "'tests'"] {
        assert!(
            drift.contains(dir),
            "漂移检测的打包目录规则缺少 {dir}（须与 build_patch_source.rs 一致）"
        );
    }
    for forbidden in ["execSync", "child_process"] {
        assert!(
            !drift.contains(forbidden),
            "漂移检测脚本不应执行外部命令（发现 {forbidden}）"
        );
    }
}

#[test]
fn ci_workflow_runs_maintenance_scripts() {
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("node --check scripts/check-official-version.mjs"),
        "CI 缺少巡检脚本语法检查"
    );
    assert!(
        ci.contains("node --check scripts/pre-release.mjs"),
        "CI 缺少发布前核对脚本语法检查"
    );
    assert!(
        ci.contains("node --check scripts/source-zip-drift.mjs"),
        "CI 缺少源码包漂移检测脚本语法检查"
    );
    assert!(
        ci.contains("check-official-version.mjs --selftest"),
        "CI 缺少巡检脚本离线自检调用"
    );
    assert!(
        ci.contains("pre-release.mjs --ci"),
        "CI 缺少发布前核对调用（应为 --ci 模式）"
    );
}

#[test]
fn manual_acceptance_checklist_covers_remaining_items() {
    let doc = read("docs/manual-acceptance.md");
    for id in [
        "T-I18N-02",
        "T-I18N-03",
        "T-I18N-04",
        "T-SHELL-01",
        "T-SHELL-04",
        "T-SHELL-06",
        "T-SHELL-07",
        "T-MENU-03",
        "T-DOM-05",
    ] {
        assert!(
            doc.contains(id),
            "docs/manual-acceptance.md 缺少验收项 {id}"
        );
    }
    assert!(
        doc.contains("不得推断通过"),
        "docs/manual-acceptance.md 未写明「未执行不得推断通过」的口径"
    );
    assert!(
        read("docs/TASKS.md").contains("docs/manual-acceptance.md"),
        "docs/TASKS.md 的 T-M4-01 未指向验收清单"
    );
}

#[test]
fn docs_reference_maintenance_scripts() {
    let testing = read("docs/testing.md");
    assert!(
        testing.contains("scripts/check-official-version.mjs"),
        "docs/testing.md 未记录巡检脚本"
    );
    assert!(
        testing.contains("scripts/pre-release.mjs"),
        "docs/testing.md 未记录发布前核对脚本"
    );
    let deploy = read("docs/install-deploy.md");
    assert!(
        deploy.contains("node scripts/pre-release.mjs"),
        "docs/install-deploy.md 发布流程未包含发布前核对脚本"
    );
}

#[test]
fn workflows_pin_every_action_to_a_commit_sha() {
    for rel in [".github/workflows/ci.yml", ".github/workflows/release.yml"] {
        let text = read(rel);
        let uses: Vec<&str> = text
            .lines()
            .filter_map(|line| line.trim().strip_prefix("uses: "))
            .collect();
        assert!(!uses.is_empty(), "{rel} 未声明任何 uses");
        for entry in uses {
            let reference = entry.split_whitespace().next().unwrap_or_default();
            let (_, sha) = reference
                .split_once('@')
                .unwrap_or_else(|| panic!("{rel} 的 uses 缺少 @ 引用：{reference}"));
            assert_eq!(
                sha.len(),
                40,
                "{rel} 的 uses 未固定提交 SHA（浮动 tag 会被上游改写）：{reference}"
            );
            assert!(
                sha.chars().all(|c| c.is_ascii_hexdigit()),
                "{rel} 的 uses 引用不是十六进制 SHA：{reference}"
            );
        }
        if text.contains("dtolnay/rust-toolchain@") {
            assert!(
                text.contains("toolchain: stable"),
                "{rel} 固定 dtolnay/rust-toolchain 的 SHA 后必须显式声明 toolchain 输入"
            );
        }
    }
}
