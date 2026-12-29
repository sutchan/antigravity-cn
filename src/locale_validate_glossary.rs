// src/locale_validate_glossary.rs v2.0.1
// 术语表校验：头部、conventions、terms 字段完整性与 keepEnglish 规则。

use crate::locale_validate_common::{
    check_header, han_re, is_non_empty_string, is_plain_object, js_str, FILE_GLOSSARY,
    GLOSSARY_STATUS,
};
use serde_json::Value;
use std::collections::HashSet;

pub fn check_glossary(doc: &Value, fail: &mut dyn FnMut(&str, String)) -> Vec<Value> {
    let file = FILE_GLOSSARY;
    if !check_header(file, doc, None, fail) {
        return Vec::new();
    }
    if !is_non_empty_string(doc.get("source")) {
        fail(file, "缺少 source".to_string());
    }
    match doc.get("conventions").and_then(Value::as_array) {
        Some(conventions) if !conventions.is_empty() => {
            for (index, item) in conventions.iter().enumerate() {
                if !is_non_empty_string(Some(item)) {
                    fail(file, format!("conventions[{index}] 不能为空"));
                }
            }
        }
        _ => fail(file, "conventions 必须为非空数组".to_string()),
    }
    let terms = match doc.get("terms").and_then(Value::as_array) {
        Some(terms) if !terms.is_empty() => terms,
        _ => {
            fail(file, "terms 必须为非空数组".to_string());
            return Vec::new();
        }
    };
    let mut seen: HashSet<String> = HashSet::new();
    for (index, term) in terms.iter().enumerate() {
        let en_prefix = term
            .get("en")
            .and_then(Value::as_str)
            .filter(|en| !en.is_empty())
            .map(|en| format!("({en})"))
            .unwrap_or_default();
        let label = format!("terms[{index}]{en_prefix}");
        if !is_plain_object(term) {
            fail(file, format!("{label} 不是对象"));
            continue;
        }
        let en_value = term.get("en");
        let en_str = en_value.and_then(Value::as_str);
        if !is_non_empty_string(en_value) {
            fail(file, format!("{label} en 不能为空"));
        } else if let Some(en) = en_str {
            if !seen.insert(en.to_string()) {
                fail(file, format!("{label} en 重复"));
            }
        }
        let zh_value = term.get("zh");
        let zh_str = zh_value.and_then(Value::as_str);
        if !is_non_empty_string(zh_value) {
            fail(file, format!("{label} zh 不能为空"));
        }
        let keep_english = term.get("keepEnglish").and_then(Value::as_bool);
        if keep_english.is_none() {
            fail(file, format!("{label} keepEnglish 必须为布尔值"));
        }
        if !is_non_empty_string(term.get("note")) {
            fail(file, format!("{label} note 不能为空"));
        }
        let status = term.get("status");
        let status_ok = status
            .and_then(Value::as_str)
            .map(|s| GLOSSARY_STATUS.contains(&s))
            .unwrap_or(false);
        if !status_ok {
            fail(file, format!("{label} status 非法：{}", js_str(status)));
        }
        if is_non_empty_string(en_value) && is_non_empty_string(zh_value) {
            let en = en_str.unwrap_or_default();
            let zh = zh_str.unwrap_or_default();
            if keep_english == Some(true) {
                if zh != en {
                    fail(file, format!("{label} keepEnglish=true 时 zh 必须等于 en"));
                }
            } else {
                if zh == en {
                    fail(file, format!("{label} 译文与英文相同且未标记 keepEnglish"));
                }
                if !han_re().is_match(zh) {
                    fail(file, format!("{label} 译文不含中文"));
                }
            }
        }
    }
    terms.clone()
}
