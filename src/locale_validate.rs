// src/locale_validate.rs v2.0.4
// 词库校验总入口：汇总补充词库、术语表与白名单校验结果并统计摘要。

use crate::locale_validate_common::is_plain_object;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

pub use crate::locale_validate_common::{
    DICT_STATUS, FILE_GLOSSARY, FILE_MAIN, FILE_RENDERER, FILE_WHITELIST, GLOSSARY_STATUS,
};
pub use crate::locale_validate_dict::check_dictionary;
pub use crate::locale_validate_glossary::check_glossary;
pub use crate::locale_validate_whitelist::check_whitelist;

#[derive(Debug, Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationSummary {
    pub renderer_entries: usize,
    pub extra_renderer_entries: usize,
    pub main_entries: usize,
    pub terms: usize,
    pub conventions: usize,
    pub official_covered: usize,
    pub keep_english: usize,
    pub excluded: usize,
    pub candidate_total: u64,
}

pub struct ValidationResult {
    pub errors: Vec<String>,
    pub summary: ValidationSummary,
}

fn load_doc(locale_dir: &Path, file: &str, errors: &mut Vec<String>) -> Option<Value> {
    let full = locale_dir.join(file);
    match fs::read_to_string(&full) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(value) => Some(value),
            Err(err) => {
                errors.push(format!("{file}: 无法读取或解析 JSON：{err}"));
                None
            }
        },
        Err(err) => {
            errors.push(format!("{file}: 无法读取或解析 JSON：{err}"));
            None
        }
    }
}

pub fn validate_locale_dir(locale_dir: &Path) -> ValidationResult {
    let mut errors: Vec<String> = Vec::new();
    let renderer_doc = load_doc(locale_dir, FILE_RENDERER, &mut errors);
    let main_doc = load_doc(locale_dir, FILE_MAIN, &mut errors);
    let glossary_doc = load_doc(locale_dir, FILE_GLOSSARY, &mut errors);
    let whitelist_doc = load_doc(locale_dir, FILE_WHITELIST, &mut errors);

    let mut allowed_same_pairs: HashSet<(String, String)> = HashSet::new();
    if let Some(items) = whitelist_doc
        .as_ref()
        .and_then(|doc| doc.get("sameAsEnAllowed"))
        .and_then(Value::as_array)
    {
        for item in items {
            if is_plain_object(item) {
                let key = item.get("key").and_then(Value::as_str).unwrap_or_default();
                let en = item.get("en").and_then(Value::as_str).unwrap_or_default();
                allowed_same_pairs.insert((key.to_string(), en.to_string()));
            }
        }
    }
    let allow_same = |entry: &Value| -> bool {
        let key = entry.get("key").and_then(Value::as_str).unwrap_or_default();
        let en = entry.get("en").and_then(Value::as_str).unwrap_or_default();
        allowed_same_pairs.contains(&(key.to_string(), en.to_string()))
            || allowed_same_pairs.contains(&(String::new(), en.to_string()))
    };
    let mut fail = |file: &str, message: String| {
        errors.push(format!("{file}: {message}"));
    };

    let renderer_entries = renderer_doc
        .as_ref()
        .map(|doc| {
            check_dictionary(
                FILE_RENDERER,
                doc,
                "renderer-extra",
                true,
                &allow_same,
                &mut fail,
            )
        })
        .unwrap_or_default();
    let main_entries = main_doc
        .as_ref()
        .map(|doc| check_dictionary(FILE_MAIN, doc, "main", true, &allow_same, &mut fail))
        .unwrap_or_default();
    let terms = glossary_doc
        .as_ref()
        .map(|doc| check_glossary(doc, &mut fail))
        .unwrap_or_default();
    let whitelist_checked = whitelist_doc
        .as_ref()
        .map(|doc| {
            check_whitelist(doc, &renderer_entries, &main_entries, &mut fail);
        })
        .is_some();

    let summary = ValidationSummary {
        renderer_entries: renderer_entries.len(),
        extra_renderer_entries: if whitelist_checked {
            whitelist_doc
                .as_ref()
                .and_then(|doc| doc.get("extraRendererEntries"))
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0)
        } else {
            0
        },
        main_entries: main_entries.len(),
        terms: terms.len(),
        conventions: glossary_doc
            .as_ref()
            .and_then(|doc| doc.get("conventions"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        official_covered: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("officialCovered"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        keep_english: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("keepEnglish"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        excluded: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("excluded"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        candidate_total: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("candidateTotal"))
            .and_then(Value::as_u64)
            .unwrap_or(0),
    };
    ValidationResult { errors, summary }
}
