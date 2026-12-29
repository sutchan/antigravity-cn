// src/locale_validate_dict.rs v2.0.1
// 渲染层/主进程补充词库校验：键格式、重复项、占位符、控制字符与未翻译检测。

use crate::locale_validate_common::{
    check_forbidden_control, check_header, check_placeholders, han_re, is_non_empty_string,
    is_plain_object, js_str, key_re, placeholder_re, DICT_STATUS,
};
use serde_json::Value;
use std::collections::HashSet;

pub fn check_dictionary(
    file: &str,
    doc: &Value,
    kind: &str,
    require_cjk_or_uppercase: bool,
    allow_same: &dyn Fn(&Value) -> bool,
    fail: &mut dyn FnMut(&str, String),
) -> Vec<Value> {
    if !check_header(file, doc, Some(kind), fail) {
        return Vec::new();
    }
    if !is_non_empty_string(doc.get("description")) {
        fail(file, "缺少 description".to_string());
    }
    let entries = match doc.get("entries").and_then(Value::as_array) {
        Some(entries) if !entries.is_empty() => entries,
        _ => {
            fail(file, "entries 必须为非空数组".to_string());
            return Vec::new();
        }
    };
    let is_renderer = kind == "renderer-extra";
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut seen_en: HashSet<String> = HashSet::new();
    let mut cleaned = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let key_prefix = entry
            .get("key")
            .and_then(Value::as_str)
            .filter(|key| !key.is_empty())
            .map(|key| format!("({key})"))
            .unwrap_or_default();
        let label = format!("entries[{index}]{key_prefix}");
        if !is_plain_object(entry) {
            fail(file, format!("{label} 不是对象"));
            continue;
        }
        let key_value = entry.get("key");
        let key_str = key_value.and_then(Value::as_str);
        if !is_non_empty_string(key_value) {
            fail(file, format!("{label} key 不能为空"));
        } else if let Some(key) = key_str {
            if key != key.trim() {
                fail(file, format!("{label} key 不能含首尾空白"));
            }
            if is_renderer {
                if key_re().is_match(key) {
                    fail(
                        file,
                        format!("{label} 渲染层 key 应为英文原文而不是点分标识"),
                    );
                }
                if key.contains('\n') {
                    fail(file, format!("{label} key 不能含换行"));
                }
            } else if !key_re().is_match(key) {
                fail(
                    file,
                    format!("{label} 主进程 key 应为点分标识（如 menu.newWindow）"),
                );
            }
            if !seen_keys.insert(key.to_string()) {
                fail(file, format!("{label} key 重复"));
            }
        }
        let en_value = entry.get("en");
        let en_str = en_value.and_then(Value::as_str);
        if !is_non_empty_string(en_value) {
            fail(file, format!("{label} en 不能为空"));
        } else if let Some(en) = en_str {
            if is_renderer {
                if key_str != Some(en) {
                    fail(file, format!("{label} 渲染层 key 必须等于 en 原文"));
                }
                if en != en.trim() {
                    fail(file, format!("{label} en 不能含首尾空白"));
                }
                if en.contains('\n') {
                    fail(file, format!("{label} en 不能含换行"));
                }
                if !seen_en.insert(en.to_string()) {
                    fail(file, format!("{label} en 重复"));
                }
            }
            check_forbidden_control(file, &format!("{label}.en"), en, !is_renderer, fail);
        }
        let zh_value = entry.get("zh");
        let zh_str = zh_value.and_then(Value::as_str);
        if !is_non_empty_string(zh_value) {
            fail(file, format!("{label} zh 不能为空"));
        } else if let Some(zh) = zh_str {
            check_forbidden_control(file, &format!("{label}.zh"), zh, true, fail);
            if zh.contains("${") {
                fail(file, format!("{label}.zh 含未转换的 ${{}} 占位符"));
            }
            if zh.contains("...") {
                fail(file, format!("{label}.zh 省略号应统一为 …"));
            }
        }
        if !is_non_empty_string(entry.get("module")) {
            fail(file, format!("{label} module 不能为空"));
        }
        if !is_non_empty_string(entry.get("location")) {
            fail(file, format!("{label} location 不能为空"));
        }
        if !entry.get("note").map(Value::is_string).unwrap_or(false) {
            fail(file, format!("{label} note 必须为字符串（可为空）"));
        }
        let status = entry.get("status");
        let status_ok = status
            .and_then(Value::as_str)
            .map(|s| DICT_STATUS.contains(&s))
            .unwrap_or(false);
        if !status_ok {
            fail(
                file,
                format!(
                    "{label} status 非法：{}（允许 {}）",
                    js_str(status),
                    DICT_STATUS.join("/")
                ),
            );
        }
        if is_non_empty_string(en_value) && is_non_empty_string(zh_value) {
            let en = en_str.unwrap_or_default();
            let zh = zh_str.unwrap_or_default();
            if en.contains("${") {
                fail(file, format!("{label}.en 含未转换的 ${{}} 占位符"));
            }
            check_placeholders(file, &label, en, zh, fail);
            if en.trim() == zh.trim() {
                if !allow_same(entry) {
                    fail(
                        file,
                        format!("{label} 译文与英文相同且未列入白名单 sameAsEnAllowed"),
                    );
                }
            } else if require_cjk_or_uppercase {
                // 去掉占位符后若仍含英文小写且完全没有中文，视为明显未翻译
                let stripped = placeholder_re().replace_all(zh, "");
                if stripped.chars().any(|c| c.is_ascii_alphabetic())
                    && stripped.chars().any(|c| c.is_ascii_lowercase())
                    && !han_re().is_match(zh)
                {
                    fail(
                        file,
                        format!("{label} 疑似未翻译：译文含英文小写且不含中文"),
                    );
                }
            }
        }
        cleaned.push(entry.clone());
    }
    cleaned
}
