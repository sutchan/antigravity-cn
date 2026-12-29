// src/locale_validate_common.rs v2.0.1
// 词库校验公共部分：文件/状态常量、正则工厂与通用校验辅助（头部、占位符、控制字符）。

use regex::Regex;
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::OnceLock;

pub const FILE_RENDERER: &str = "renderer-extra.json";
pub const FILE_MAIN: &str = "main.json";
pub const FILE_GLOSSARY: &str = "glossary.json";
pub const FILE_WHITELIST: &str = "whitelist.json";

pub const DICT_STATUS: [&str; 2] = ["ai-reviewed", "reviewed"];
pub const GLOSSARY_STATUS: [&str; 3] = ["official", "ai-reviewed", "reviewed"];

pub(crate) fn han_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\p{Han}").expect("汉字正则恒合法"))
}

pub(crate) fn placeholder_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{([A-Za-z_][A-Za-z0-9_]*)\}").expect("占位符正则恒合法"))
}

fn forbidden_ctrl_re(allow_newline: bool) -> &'static Regex {
    static WITH_NEWLINE: OnceLock<Regex> = OnceLock::new();
    static WITHOUT_NEWLINE: OnceLock<Regex> = OnceLock::new();
    if allow_newline {
        WITH_NEWLINE.get_or_init(|| {
            Regex::new(r"[\u{0000}-\u{0008}\u{000B}\u{000C}\u{000E}-\u{001F}\u{007F}\u{202A}-\u{202E}\u{2066}-\u{2069}]")
                .expect("控制字符正则恒合法")
        })
    } else {
        WITHOUT_NEWLINE.get_or_init(|| {
            Regex::new(r"[\u{0000}-\u{0008}\u{000A}\u{000B}\u{000C}\u{000E}-\u{001F}\u{007F}\u{202A}-\u{202E}\u{2066}-\u{2069}]")
                .expect("控制字符正则恒合法")
        })
    }
}

pub(crate) fn key_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z][A-Za-z0-9]*(\.[A-Za-z0-9]+)+$").expect("key 正则恒合法"))
}

fn date_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("日期正则恒合法"))
}

pub(crate) fn is_non_empty_string(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .map(|text| !text.trim().is_empty())
        .unwrap_or(false)
}

pub(crate) fn is_plain_object(value: &Value) -> bool {
    value.is_object()
}

pub(crate) fn js_str(value: Option<&Value>) -> String {
    match value {
        Some(v) => serde_json::to_string(v).unwrap_or_else(|_| "null".to_string()),
        None => "undefined".to_string(),
    }
}

fn placeholder_set(text: &str) -> Vec<String> {
    let mut set: BTreeSet<String> = BTreeSet::new();
    for caps in placeholder_re().captures_iter(text) {
        if let Some(m) = caps.get(1) {
            set.insert(m.as_str().to_string());
        }
    }
    set.into_iter().collect()
}

pub(crate) fn check_placeholders(
    file: &str,
    label: &str,
    en: &str,
    zh: &str,
    fail: &mut dyn FnMut(&str, String),
) {
    let a = placeholder_set(en).join(",");
    let b = placeholder_set(zh).join(",");
    if a != b {
        fail(file, format!("{label} 占位符集合不一致：en=[{a}] zh=[{b}]"));
    }
}

pub(crate) fn check_forbidden_control(
    file: &str,
    label: &str,
    text: &str,
    allow_newline: bool,
    fail: &mut dyn FnMut(&str, String),
) {
    if forbidden_ctrl_re(allow_newline).is_match(text) {
        fail(file, format!("{label} 含非法控制字符"));
    }
}

pub(crate) fn check_header(
    file: &str,
    doc: &Value,
    kind: Option<&str>,
    fail: &mut dyn FnMut(&str, String),
) -> bool {
    if !is_plain_object(doc) {
        fail(file, "顶层必须是对象".to_string());
        return false;
    }
    let schema = doc.get("schemaVersion");
    if schema.and_then(Value::as_u64) != Some(1) {
        fail(
            file,
            format!("schemaVersion 应为 1（当前 {}）", js_str(schema)),
        );
    }
    let locale = doc.get("locale");
    if locale.and_then(Value::as_str) != Some("zh-CN") {
        fail(
            file,
            format!("locale 应为 zh-CN（当前 {}）", js_str(locale)),
        );
    }
    if let Some(kind) = kind {
        let actual = doc.get("kind");
        if actual.and_then(Value::as_str) != Some(kind) {
            fail(file, format!("kind 应为 {kind}（当前 {}）", js_str(actual)));
        }
    }
    if !is_non_empty_string(doc.get("baseline")) && !is_non_empty_string(doc.get("description")) {
        fail(file, "缺少 baseline/description".to_string());
    }
    let updated_at = doc.get("updatedAt");
    let updated_ok = updated_at
        .and_then(Value::as_str)
        .map(|text| date_re().is_match(text))
        .unwrap_or(false);
    if !updated_ok {
        fail(
            file,
            format!("updatedAt 应为 YYYY-MM-DD（当前 {}）", js_str(updated_at)),
        );
    }
    true
}
