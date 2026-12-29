// tests/main_literals.rs v2.0.0
// full 模式主进程定点字面量本地化测试：缺失/重复/目标文件缺失时拒绝写入（不产生半补丁）。

mod common;

use antigravity_cn::asar::parse_asar;
use antigravity_cn::baseline::Anchors;
use antigravity_cn::fixtures::{main_template, make_asar, ANCHOR_EARLY, ANCHOR_SETUP};
use antigravity_cn::inject_build::build_patched_asar;

fn fixture_anchors() -> Anchors {
    Anchors {
        main_js_setup_call: ANCHOR_SETUP.to_string(),
        main_js_early_hook: Some(ANCHOR_EARLY.to_string()),
        preload_web_frame: Some("webFrame".to_string()),
    }
}

fn build_full(buffer: &[u8]) -> Result<Vec<u8>, antigravity_cn::errors::PatchError> {
    let parsed = parse_asar(buffer)?;
    build_patched_asar(buffer, &parsed, "full", &fixture_anchors())
}

#[test]
fn rejects_when_target_literal_missing() {
    let broken = make_asar(
        "2.43.1",
        &main_template(),
        &[(
            "dist/computer/computerTray.js",
            b"\"use strict\";\nmodule.exports = {};\n".to_vec(),
        )],
    );
    let err = build_full(&broken).expect_err("字面量缺失应拒绝");
    assert!(err.message.contains("主进程字面量缺失或重复"));
}

#[test]
fn rejects_when_target_literal_duplicated() {
    let dup = make_asar(
        "2.43.1",
        &main_template(),
        &[(
            "dist/computer/computerTray.js",
            b"'An agent needs your confirmation';'An agent needs your confirmation';'An agent needs your permission';".to_vec(),
        )],
    );
    let err = build_full(&dup).expect_err("字面量重复应拒绝");
    assert!(err.message.contains("主进程字面量缺失或重复"));
}

#[test]
fn rejects_when_target_file_missing() {
    let buffer = make_asar("2.43.1", &main_template(), &[]);
    let mut parsed = parse_asar(&buffer).unwrap();
    parsed.header["files"]["dist"]["files"]["computer"]["files"]
        .as_object_mut()
        .unwrap()
        .remove("computerTray.js");
    let err = build_patched_asar(&buffer, &parsed, "full", &fixture_anchors())
        .expect_err("目标文件缺失应拒绝");
    assert!(err.message.contains("主进程字面量目标文件缺失"));
}
