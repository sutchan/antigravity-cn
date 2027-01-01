// src/official_check_io.rs v2.0.3
// T-LOC-06 只读输入解析：白名单 officialCovered / renderer-extra 键与官方 en.json、zh-CN.json 消息表。

use crate::errors::{io_failed, usage_error, PatchError};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CoveredEntry {
    pub en: String,
    pub official_ids: Vec<String>,
}

fn load_json(path: &Path, label: &str) -> Result<Value, PatchError> {
    let text =
        fs::read_to_string(path).map_err(|err| io_failed(format!("无法读取{label}：{err}")))?;
    serde_json::from_str(&text).map_err(|err| usage_error(format!("{label} 不是合法 JSON：{err}")))
}

pub fn load_covered(root: &Path) -> Result<Vec<CoveredEntry>, PatchError> {
    let path = root.join("locales").join("zh-CN").join("whitelist.json");
    let doc = load_json(&path, "白名单文件")?;
    let items = doc
        .get("officialCovered")
        .and_then(Value::as_array)
        .ok_or_else(|| usage_error("白名单缺少 officialCovered 数组"))?;
    let mut covered = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let en = item
            .get("en")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| usage_error(format!("officialCovered[{index}] 缺少 en")))?;
        let ids = item
            .get("officialIds")
            .and_then(Value::as_array)
            .ok_or_else(|| usage_error(format!("officialCovered[{index}] 缺少 officialIds")))?;
        let mut official_ids = Vec::with_capacity(ids.len());
        for id in ids {
            let id = id
                .as_str()
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    usage_error(format!(
                        "officialCovered[{index}] 的 officialIds 必须为数字字符串"
                    ))
                })?;
            official_ids.push(id.to_string());
        }
        covered.push(CoveredEntry {
            en: en.to_string(),
            official_ids,
        });
    }
    Ok(covered)
}

pub fn load_renderer_extra_keys(root: &Path) -> Result<Vec<String>, PatchError> {
    let path = root
        .join("locales")
        .join("zh-CN")
        .join("renderer-extra.json");
    let doc = load_json(&path, "renderer-extra 词库")?;
    let entries = doc
        .get("entries")
        .and_then(Value::as_array)
        .ok_or_else(|| usage_error("renderer-extra 缺少 entries 数组"))?;
    let mut keys = Vec::new();
    for entry in entries {
        if let Some(en) = entry.get("en").and_then(Value::as_str) {
            keys.push(en.to_string());
        }
    }
    Ok(keys)
}

/// 解析官方语言包：顶层为 `{ "<消息ID>": { "message": "..." } }`，兼容值为字符串的简化输入。
pub fn parse_official_messages(
    text: &str,
    label: &str,
) -> Result<BTreeMap<String, String>, PatchError> {
    let value: Value = serde_json::from_str(text)
        .map_err(|err| usage_error(format!("{label} 不是合法 JSON：{err}")))?;
    let object = value
        .as_object()
        .ok_or_else(|| usage_error(format!("{label} 顶层必须为消息 ID 映射对象")))?;
    let mut messages = BTreeMap::new();
    for (id, entry) in object {
        let message = entry
            .get("message")
            .and_then(Value::as_str)
            .or_else(|| entry.as_str())
            .ok_or_else(|| usage_error(format!("{label} 消息 {id} 缺少 message 字段")))?;
        messages.insert(id.clone(), message.to_string());
    }
    Ok(messages)
}
