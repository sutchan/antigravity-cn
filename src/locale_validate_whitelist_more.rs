// src/locale_validate_whitelist_more.rs v2.0.1
// 白名单校验续：sameAsEnAllowed 条目匹配与候选覆盖度自洽检查。

use crate::locale_validate_common::{is_non_empty_string, is_plain_object, js_str, FILE_WHITELIST};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

type Claim<'a> = dyn FnMut(&str, &str, &mut dyn FnMut(&str, String)) + 'a;

pub(crate) fn check_excluded(
    doc: &Value,
    renderer_set: &HashSet<String>,
    claim: &mut Claim<'_>,
    fail: &mut dyn FnMut(&str, String),
) {
    let file = FILE_WHITELIST;
    let excluded = doc.get("excluded");
    if !excluded.map(Value::is_array).unwrap_or(false) {
        fail(file, "excluded 必须为数组".to_string());
    } else if let Some(items) = excluded.and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("excluded[{index}]");
            if !is_plain_object(item) {
                fail(file, format!("{label} 不是对象"));
                continue;
            }
            let en_value = item.get("en");
            if !is_non_empty_string(en_value) {
                fail(file, format!("{label} en 不能为空"));
            } else if let Some(en) = en_value.and_then(Value::as_str) {
                if !seen.insert(en.to_string()) {
                    fail(file, format!("{label} en 重复"));
                }
                claim("excluded", en, fail);
                if renderer_set.contains(en) {
                    fail(file, format!("{label} 不应同时出现在 renderer-extra"));
                }
            }
            if !is_non_empty_string(item.get("category")) {
                fail(file, format!("{label} category 不能为空"));
            }
            if !is_non_empty_string(item.get("reason")) {
                fail(file, format!("{label} reason 不能为空"));
            }
            if !is_non_empty_string(item.get("location")) {
                fail(file, format!("{label} location 不能为空"));
            }
        }
    }
}

pub(crate) fn check_same_as_en(
    doc: &Value,
    main_entries: &[Value],
    renderer_set: &HashSet<String>,
    main_by_key: &HashMap<String, String>,
    fail: &mut dyn FnMut(&str, String),
) {
    let file = FILE_WHITELIST;
    if let Some(items) = doc.get("sameAsEnAllowed").and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("sameAsEnAllowed[{index}]");
            if !is_plain_object(item) {
                fail(file, format!("{label} 不是对象"));
                continue;
            }
            let en_value = item.get("en");
            if !is_non_empty_string(en_value) {
                fail(file, format!("{label} en 不能为空"));
            }
            if !is_non_empty_string(item.get("reason")) {
                fail(file, format!("{label} reason 不能为空"));
            }
            let key = item.get("key").and_then(Value::as_str).unwrap_or_default();
            let en = en_value.and_then(Value::as_str).unwrap_or_default();
            let pair = format!("{key}|{en}");
            if !seen.insert(pair) {
                fail(file, format!("{label} 重复"));
            }
            let exists = if !key.is_empty() {
                main_by_key
                    .get(key)
                    .map(|value| value == en)
                    .unwrap_or(false)
            } else {
                main_entries
                    .iter()
                    .any(|entry| entry.get("en").and_then(Value::as_str) == Some(en))
                    || renderer_set.contains(en)
            };
            if !exists {
                fail(
                    file,
                    format!("{label} 未匹配到词库条目：{}", js_str(Some(item))),
                );
            }
        }
    }
}

// 覆盖度自洽：官方覆盖 + 渲染层候选译文（扣除扫描外补充）+ 保留英文 + 排除 = candidateTotal
pub(crate) fn check_coverage(
    doc: &Value,
    renderer_entries: &[Value],
    candidate_total: Option<u64>,
    fail: &mut dyn FnMut(&str, String),
) {
    let file = FILE_WHITELIST;
    if let (Some(official), Some(keep), Some(excl), Some(extra_items), Some(total)) = (
        doc.get("officialCovered").and_then(Value::as_array),
        doc.get("keepEnglish").and_then(Value::as_array),
        doc.get("excluded").and_then(Value::as_array),
        doc.get("extraRendererEntries").and_then(Value::as_array),
        candidate_total,
    ) {
        let extra_count = extra_items.len() as i64;
        let translated_candidates = renderer_entries.len() as i64 - extra_count;
        let sum =
            official.len() as i64 + translated_candidates + keep.len() as i64 + excl.len() as i64;
        if sum != total as i64 {
            fail(
                file,
                format!(
                    "候选覆盖数不自洽：officialCovered({}) + renderer候选译文({}) + keepEnglish({}) + excluded({}) = {}，应等于 candidateTotal({})",
                    official.len(),
                    translated_candidates,
                    keep.len(),
                    excl.len(),
                    sum,
                    total
                ),
            );
        }
    }
}
