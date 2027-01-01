// tests/official_check.rs v2.0.3
// T-LOC-06 官方 zh-CN.json / en.json 键变化检测：对照 real whitelist 的 officialCovered 验证报告与 CLI 退出码。

use antigravity_cn::official_check::{check_official_locales, render_official_report};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read_json(rel: &str) -> Value {
    let text = fs::read_to_string(root().join(rel)).unwrap_or_else(|_| panic!("读取 {rel} 失败"));
    serde_json::from_str(&text).unwrap_or_else(|_| panic!("解析 {rel} 失败"))
}

/// 从真实 whitelist.officialCovered 构造官方消息表：键为官方 ID，值为英文/中文 message。
fn synthetic_messages() -> (BTreeMap<String, String>, BTreeMap<String, String>) {
    let whitelist = read_json("locales/zh-CN/whitelist.json");
    let items = whitelist["officialCovered"]
        .as_array()
        .expect("officialCovered");
    let mut en = BTreeMap::new();
    let mut zh = BTreeMap::new();
    for item in items {
        let text = item["en"].as_str().expect("en");
        for id in item["officialIds"].as_array().expect("officialIds") {
            let id = id.as_str().expect("id").to_string();
            en.insert(id.clone(), text.to_string());
            zh.insert(id.clone(), format!("中文-{id}"));
        }
    }
    (en, zh)
}

fn official_json(messages: &BTreeMap<String, String>) -> String {
    let mut object = serde_json::Map::new();
    for (id, message) in messages {
        object.insert(id.clone(), json!({ "message": message }));
    }
    Value::Object(object).to_string()
}

fn covered_items() -> Vec<Value> {
    read_json("locales/zh-CN/whitelist.json")["officialCovered"]
        .as_array()
        .expect("officialCovered")
        .clone()
}

#[test]
fn matching_official_locales_have_no_affected_entries() {
    let (en, zh) = synthetic_messages();
    let report =
        check_official_locales(root(), &official_json(&en), &official_json(&zh)).expect("检测");
    let items = covered_items();
    assert_eq!(report.checked_entries, items.len());
    let total_ids: usize = items
        .iter()
        .map(|item| item["officialIds"].as_array().unwrap().len())
        .sum();
    assert_eq!(report.checked_ids, total_ids);
    assert!(report.affected_entries.is_empty());
    assert_eq!(report.en_keys, en.len());
    assert_eq!(report.zh_keys, zh.len());
    let text = render_official_report(&report);
    assert!(text.contains("官方词条检测通过"));
    assert!(text.contains(&format!("检查覆盖项：{} 个", items.len())));
}

#[test]
fn detects_missing_zh_missing_key_and_en_changed() {
    let (mut en, mut zh) = synthetic_messages();
    let items = covered_items();
    let first_id = |index: usize| {
        items[index]["officialIds"].as_array().unwrap()[0]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (id_missing_zh, id_missing_key, id_en_changed) = (first_id(0), first_id(1), first_id(2));

    zh.remove(&id_missing_zh);
    en.remove(&id_missing_key);
    zh.remove(&id_missing_key);
    en.insert(
        id_en_changed.clone(),
        "Changed Official English".to_string(),
    );

    let report =
        check_official_locales(root(), &official_json(&en), &official_json(&zh)).expect("检测");
    assert_eq!(report.affected_entries.len(), 3);
    let reasons: BTreeMap<String, String> = report
        .affected_entries
        .iter()
        .flat_map(|entry| entry.issues.iter())
        .map(|issue| (issue.official_id.clone(), issue.reason.clone()))
        .collect();
    assert_eq!(reasons[id_missing_zh.as_str()], "missing-zh");
    assert_eq!(reasons[id_missing_key.as_str()], "missing-key");
    assert_eq!(reasons[id_en_changed.as_str()], "en-changed");
    let text = render_official_report(&report);
    assert!(text.contains("官方词条变化影响 3 个 officialCovered 覆盖项"));
    assert!(text.contains("missing-zh"));
    assert!(text.contains("en-changed"));
}

#[test]
fn reports_renderer_extra_keys_now_covered_by_official_en() {
    let (mut en, zh) = synthetic_messages();
    let covered_en: BTreeSet<String> = covered_items()
        .iter()
        .map(|item| item["en"].as_str().unwrap().to_string())
        .collect();
    let extra = read_json("locales/zh-CN/renderer-extra.json");
    let candidate = extra["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["en"].as_str())
        .find(|en| !covered_en.contains(*en))
        .expect("存在未被 officialCovered 覆盖的 renderer-extra 条目")
        .to_string();
    en.insert("9000000000000000001".to_string(), candidate.clone());
    let mut zh = zh;
    zh.insert(
        "9000000000000000001".to_string(),
        "官方新增中文".to_string(),
    );

    let report =
        check_official_locales(root(), &official_json(&en), &official_json(&zh)).expect("检测");
    assert!(report.affected_entries.is_empty());
    assert_eq!(report.newly_covered, vec![candidate.clone()]);
    assert!(render_official_report(&report).contains(&candidate));
}

#[test]
fn cli_check_official_exit_codes_and_json_output() {
    let (mut en, mut zh) = synthetic_messages();
    let dir: PathBuf =
        std::env::temp_dir().join(format!("agcn-official-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("创建临时目录");
    let en_path = dir.join("en.json");
    let zh_path = dir.join("zh-CN.json");
    fs::write(&en_path, official_json(&en)).unwrap();
    fs::write(&zh_path, official_json(&zh)).unwrap();

    let exe = env!("CARGO_BIN_EXE_agcn");
    let root_arg = root().to_string_lossy().into_owned();
    let en_arg = en_path.to_string_lossy().into_owned();
    let zh_arg = zh_path.to_string_lossy().into_owned();

    let ok = Command::new(exe)
        .args([
            "check-official",
            "--root",
            &root_arg,
            "--official-en",
            &en_arg,
            "--official-zh",
            &zh_arg,
            "--json",
        ])
        .output()
        .expect("运行 agcn 失败");
    assert_eq!(
        ok.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let report: Value = serde_json::from_slice(&ok.stdout).expect("stdout 应为 JSON");
    assert_eq!(report["affectedEntries"], json!([]));
    assert_eq!(report["checkedEntries"], json!(covered_items().len()));

    let removed: String = covered_items()[0]["officialIds"][0]
        .as_str()
        .unwrap()
        .to_string();
    zh.remove(&removed);
    en.remove(&removed);
    fs::write(&en_path, official_json(&en)).unwrap();
    fs::write(&zh_path, official_json(&zh)).unwrap();
    let affected = Command::new(exe)
        .args([
            "check-official",
            "--root",
            &root_arg,
            "--official-en",
            &en_arg,
            "--official-zh",
            &zh_arg,
            "--json",
        ])
        .output()
        .expect("运行 agcn 失败");
    assert_eq!(affected.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&affected.stdout).expect("stdout 应为 JSON");
    assert_eq!(
        report["affectedEntries"][0]["issues"][0]["reason"],
        "missing-key"
    );

    let missing_arg = Command::new(exe)
        .args(["check-official", "--root", &root_arg])
        .output()
        .expect("运行 agcn 失败");
    assert_eq!(missing_arg.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing_arg.stderr).contains("--official-en"));

    let _ = fs::remove_dir_all(&dir);
}
