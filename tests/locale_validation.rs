// tests/locale_validation.rs v2.0.0
// 词库静态校验的端到端与核心校验函数单测（对应 docs/testing.md T-LOC 系列）。

mod common;

use antigravity_cn::locale_validate::{
    check_dictionary, check_glossary, check_whitelist, validate_locale_dir,
};
use common::Sandbox;
use serde_json::{json, Value};
use std::path::Path;

fn make_header(extra: Value) -> Value {
    let mut base = json!({
        "schemaVersion": 1,
        "locale": "zh-CN",
        "description": "测试词库",
        "updatedAt": "2026-12-26",
    });
    if let (Some(base_obj), Some(extra_obj)) = (base.as_object_mut(), extra.as_object()) {
        for (key, value) in extra_obj {
            base_obj.insert(key.clone(), value.clone());
        }
    }
    base
}

fn make_entry(extra: Value) -> Value {
    let mut base = json!({
        "key": "menu.newWindow",
        "en": "New Window",
        "zh": "新建窗口",
        "module": "menu",
        "location": "menu-bar",
        "note": "",
        "status": "reviewed",
    });
    if let (Some(base_obj), Some(extra_obj)) = (base.as_object_mut(), extra.as_object()) {
        for (key, value) in extra_obj {
            base_obj.insert(key.clone(), value.clone());
        }
    }
    base
}

#[test]
fn validates_current_locales_and_reports_counts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let result = validate_locale_dir(&root.join("locales").join("zh-CN"));
    assert!(
        result.errors.is_empty(),
        "词库校验应通过，实际错误：{:?}",
        result.errors
    );
    assert_eq!(result.summary.renderer_entries, 197);
    assert_eq!(result.summary.main_entries, 270);
    assert_eq!(result.summary.terms, 30);
    assert_eq!(result.summary.candidate_total, 293);
}

#[test]
fn placeholder_mismatch_is_reported() {
    let doc = make_header(json!({
        "kind": "main",
        "entries": [make_entry(json!({ "en": "Open {name}", "zh": "打开" }))],
    }));
    let mut errors: Vec<String> = Vec::new();
    let mut fail = |file: &str, message: String| errors.push(format!("{file}: {message}"));
    check_dictionary("main.json", &doc, "main", true, &|_| false, &mut fail);
    assert!(
        errors.iter().any(|e| e.contains("占位符集合不一致")),
        "{errors:?}"
    );
}

#[test]
fn duplicate_key_is_reported() {
    let doc = make_header(json!({
        "kind": "main",
        "entries": [make_entry(json!({})), make_entry(json!({}))],
    }));
    let mut errors: Vec<String> = Vec::new();
    let mut fail = |file: &str, message: String| errors.push(format!("{file}: {message}"));
    check_dictionary("main.json", &doc, "main", true, &|_| false, &mut fail);
    assert!(errors.iter().any(|e| e.contains("key 重复")), "{errors:?}");
}

#[test]
fn invalid_glossary_status_is_reported() {
    let doc = make_header(json!({
        "source": "官方词条",
        "conventions": ["统一术语"],
        "terms": [{ "en": "Agent", "zh": "智能体", "keepEnglish": false, "note": "测试", "status": "draft" }],
    }));
    let mut errors: Vec<String> = Vec::new();
    let mut fail = |file: &str, message: String| errors.push(format!("{file}: {message}"));
    check_glossary(&doc, &mut fail);
    assert!(
        errors.iter().any(|e| e.contains("status 非法")),
        "{errors:?}"
    );
}

#[test]
fn whitelist_candidate_total_mismatch_is_reported() {
    let doc = make_header(json!({
        "description": "白名单",
        "candidateTotal": 1,
        "officialCovered": [],
        "keepEnglish": [],
        "excluded": [],
        "extraRendererEntries": [],
    }));
    let mut errors: Vec<String> = Vec::new();
    let mut fail = |file: &str, message: String| errors.push(format!("{file}: {message}"));
    check_whitelist(&doc, &[], &[], &mut fail);
    assert!(
        errors.iter().any(|e| e.contains("候选覆盖数不自洽")),
        "{errors:?}"
    );
}

#[test]
fn validator_reports_missing_locale_dir() {
    let sandbox = Sandbox::new("locale-missing");
    let result = validate_locale_dir(&sandbox.path("locales/zh-CN"));
    assert_eq!(result.errors.len(), 4);
}
