// tests/core_hardening.rs v2.0.0
// 中低危加固单元测试：asar 边界校验、原子写入不残留临时文件、日志路径与凭据脱敏。

mod common;

use antigravity_cn::asar::parse_asar;
use antigravity_cn::asar::read_entry;
use antigravity_cn::asar_pack::patch_asar_buffer;
use antigravity_cn::atomic::atomic_write_file;
use antigravity_cn::fixtures::make_default_asar;
use antigravity_cn::logger::Logger;
use common::Sandbox;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;
use std::sync::{Arc, Mutex};

#[test]
fn read_entry_rejects_out_of_bounds_size_and_negative_offset() {
    let buf = make_default_asar("2.43.1");
    let mut parsed = parse_asar(&buf).unwrap();
    parsed.header["files"]["dist"]["files"]["preload.js"]["size"] = json!(1024 * 1024);
    let err = read_entry(&buf, &parsed, "dist/preload.js").expect_err("越界 size 应报错");
    assert!(err.message.contains("条目偏移越界"));

    let mut negative = parse_asar(&buf).unwrap();
    negative.header["files"]["dist"]["files"]["main.js"]["offset"] = json!(-16);
    let err = read_entry(&buf, &negative, "dist/main.js").expect_err("负偏移应报错");
    assert!(err.message.contains("条目偏移越界"));
}

#[test]
fn patch_asar_buffer_rejects_out_of_bounds_when_reading_untouched_entry() {
    let buf = make_default_asar("2.43.1");
    let mut parsed = parse_asar(&buf).unwrap();
    parsed.header["files"]["dist"]["files"]["main.js"]["offset"] = json!("999999");
    let mut replace = BTreeMap::new();
    replace.insert("dist/preload.js".to_string(), b"// replaced\n".to_vec());
    let add = BTreeMap::new();
    let err = patch_asar_buffer(&buf, &parsed, &replace, &add).expect_err("越界偏移应报错");
    assert!(err.message.contains("条目偏移越界"));
}

#[test]
fn atomic_write_overwrites_and_leaves_no_temp_files() {
    let sandbox = Sandbox::new("core-atomic");
    let target = sandbox.path("nested/data.bin");
    atomic_write_file(&target, b"first").unwrap();
    atomic_write_file(&target, b"second").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"second");
    let leftovers: Vec<String> = fs::read_dir(target.parent().unwrap())
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("agcn-tmp"))
        .collect();
    assert!(leftovers.is_empty(), "残留临时文件：{leftovers:?}");
}

#[test]
fn logger_redacts_user_paths_bearer_and_url_tokens() {
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink_lines = Arc::clone(&lines);
    let logger = Logger::with_sink(move |line: &str| {
        sink_lines.lock().unwrap().push(line.to_string());
    });
    let win_home = "C:\\Users\\Alice\\AppData\\Antigravity\\app_storage.json";
    let nix_home = "/home/bob/.config/agy/settings.json";
    logger.warn(
        "install",
        &format!("读取 {win_home} 与 {nix_home} 失败"),
        Some(&json!({
            "path": win_home,
            "auth": "Authorization: Bearer secret-abc.def",
            "url": "https://example.com/api?token=qwerty&x=1",
        })),
    );
    let line = lines.lock().unwrap().join("\n");
    assert!(!line.contains("Alice"));
    assert!(!line.contains("bob"));
    assert!(line.contains("C:\\Users\\%USER%\\AppData"));
    assert!(line.contains("/home/%USER%/.config"));
    assert!(!line.contains("secret-abc.def"));
    assert!(line.contains("Bearer [redacted]"));
    assert!(line.contains("token=[redacted]&x=1"));
}

#[test]
fn logger_strips_control_chars_and_newlines() {
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink_lines = Arc::clone(&lines);
    let logger = Logger::with_sink(move |line: &str| {
        sink_lines.lock().unwrap().push(line.to_string());
    });
    logger.info(
        "install",
        "token=abc\r\n\t shattered",
        Some(&json!({ "sha256": "deadbeef" })),
    );
    let collected = lines.lock().unwrap().clone();
    assert_eq!(collected.len(), 1);
    assert!(!collected[0].contains('\r'));
    assert!(!collected[0].contains('\n'));
    assert!(!collected[0].contains('\t'));
    assert!(!collected[0].contains("token=abc"));
    assert!(collected[0].contains("token=[redacted]"));
    assert!(collected[0].contains("\"sha256\":\"deadbeef\""));
    Logger::null().error("x", "y", None);
}
