// src/locale_validate_whitelist.rs v2.0.1
// 白名单校验：officialCovered / keepEnglish / excluded / extraRendererEntries /
// sameAsEnAllowed 的字段、跨表重复、存在性与覆盖度自洽。

use crate::locale_validate_common::{
    check_header, is_non_empty_string, is_plain_object, js_str, FILE_WHITELIST,
};
use crate::locale_validate_whitelist_more::{check_coverage, check_excluded, check_same_as_en};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub fn check_whitelist(
    doc: &Value,
    renderer_entries: &[Value],
    main_entries: &[Value],
    fail: &mut dyn FnMut(&str, String),
) -> bool {
    let file = FILE_WHITELIST;
    if !check_header(file, doc, None, fail) {
        return false;
    }
    if !is_non_empty_string(doc.get("description")) {
        fail(file, "缺少 description".to_string());
    }
    let candidate_total = doc.get("candidateTotal").and_then(Value::as_u64);
    if candidate_total.map(|n| n == 0).unwrap_or(true) {
        fail(file, "candidateTotal 必须为正整数".to_string());
    }
    let renderer_set: HashSet<String> = renderer_entries
        .iter()
        .filter_map(|entry| entry.get("en").and_then(Value::as_str).map(String::from))
        .collect();
    let main_by_key: HashMap<String, String> = main_entries
        .iter()
        .filter_map(|entry| {
            let key = entry.get("key").and_then(Value::as_str)?;
            let en = entry.get("en").and_then(Value::as_str)?;
            Some((key.to_string(), en.to_string()))
        })
        .collect();

    let mut seen_across: HashMap<String, String> = HashMap::new();
    let mut claim = |category: &str, en: &str, fail: &mut dyn FnMut(&str, String)| {
        if let Some(previous) = seen_across.get(en) {
            fail(
                file,
                format!(
                    "{category} 的 en 与 {previous} 重复：{}",
                    js_str(Some(&Value::String(en.to_string())))
                ),
            );
        } else {
            seen_across.insert(en.to_string(), category.to_string());
        }
    };

    let official_covered = doc.get("officialCovered");
    if !official_covered.map(Value::is_array).unwrap_or(false) {
        fail(file, "officialCovered 必须为数组".to_string());
    } else if let Some(items) = official_covered.and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("officialCovered[{index}]");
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
                claim("officialCovered", en, &mut *fail);
                if renderer_set.contains(en) {
                    fail(
                        file,
                        format!("{label} 与 renderer-extra 重复（官方已覆盖项不应再进补充词库）"),
                    );
                }
            }
            let ids_ok = item
                .get("officialIds")
                .and_then(Value::as_array)
                .map(|ids| {
                    !ids.is_empty()
                        && ids.iter().all(|id| {
                            id.as_str()
                                .map(|text| {
                                    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
                                })
                                .unwrap_or(false)
                        })
                })
                .unwrap_or(false);
            if !ids_ok {
                fail(
                    file,
                    format!("{label} officialIds 必须为非空数字字符串数组"),
                );
            }
            if !is_non_empty_string(item.get("note")) {
                fail(file, format!("{label} note 不能为空"));
            }
        }
    }

    let keep_english = doc.get("keepEnglish");
    if !keep_english.map(Value::is_array).unwrap_or(false) {
        fail(file, "keepEnglish 必须为数组".to_string());
    } else if let Some(items) = keep_english.and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("keepEnglish[{index}]");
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
                claim("keepEnglish", en, &mut *fail);
                if renderer_set.contains(en) {
                    fail(file, format!("{label} 不应同时出现在 renderer-extra"));
                }
            }
            if item.get("category").and_then(Value::as_str) != Some("keep-english") {
                fail(file, format!("{label} category 应为 keep-english"));
            }
            if !is_non_empty_string(item.get("reason")) {
                fail(file, format!("{label} reason 不能为空"));
            }
            if !is_non_empty_string(item.get("location")) {
                fail(file, format!("{label} location 不能为空"));
            }
        }
    }

    check_excluded(doc, &renderer_set, &mut claim, fail);

    let extra = doc.get("extraRendererEntries");
    if !extra.map(Value::is_array).unwrap_or(false) {
        fail(file, "extraRendererEntries 必须为数组".to_string());
    } else if let Some(items) = extra.and_then(Value::as_array) {
        for (index, item) in items.iter().enumerate() {
            let label = format!("extraRendererEntries[{index}]");
            if !is_non_empty_string(Some(item)) {
                fail(file, format!("{label} 必须为非空字符串"));
            } else if let Some(en) = item.as_str() {
                claim("extraRendererEntries", en, &mut *fail);
                if !renderer_set.contains(en) {
                    fail(
                        file,
                        format!(
                            "{label} 在 renderer-extra.json 中不存在：{}",
                            js_str(Some(item))
                        ),
                    );
                }
            }
        }
    }

    check_same_as_en(doc, main_entries, &renderer_set, &main_by_key, fail);
    check_coverage(doc, renderer_entries, candidate_total, fail);
    true
}
