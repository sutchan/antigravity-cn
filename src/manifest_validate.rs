// src/manifest_validate.rs v2.0.1
// 补丁清单 JSON 结构校验：字段类型、SHA-256 格式与枚举值检查，供读取与写入共用。

use crate::manifest::{Manifest, MANIFEST_SCHEMA};
use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

fn hex64_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-f0-9]{64}$").expect("hex 正则恒定合法"))
}

pub(crate) fn validate_manifest_value(value: &Value) -> Result<Manifest, String> {
    let fail = |why: &str| format!("补丁清单无效：{why}");
    let obj = value.as_object().ok_or_else(|| fail("不是对象"))?;
    let schema = obj
        .get("schema")
        .and_then(Value::as_u64)
        .ok_or_else(|| fail("schema 版本不匹配"))?;
    if schema != MANIFEST_SCHEMA as u64 {
        return Err(fail("schema 版本不匹配"));
    }
    let tool_version = obj
        .get("toolVersion")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| fail("缺少 toolVersion"))?;
    let mode = obj
        .get("mode")
        .and_then(Value::as_str)
        .filter(|m| *m == "minimal" || *m == "full")
        .ok_or_else(|| fail("mode 无效"))?;
    let app_version = obj
        .get("appVersion")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| fail("缺少 appVersion"))?;
    for field in ["originalSha256", "patchedSha256", "backupSha256"] {
        let valid = obj
            .get(field)
            .and_then(Value::as_str)
            .map(|s| hex64_regex().is_match(s))
            .unwrap_or(false);
        if !valid {
            return Err(fail(&format!("{field} 不是有效 SHA-256")));
        }
    }
    let backup_file = obj
        .get("backupFile")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| fail("缺少 backupFile"))?;
    let modified_files = obj
        .get("modifiedFiles")
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
        .and_then(|items| {
            items
                .iter()
                .map(|item| item.as_str().map(String::from))
                .collect::<Option<Vec<String>>>()
        })
        .ok_or_else(|| fail("modifiedFiles 为空"))?;
    let patched_at = obj
        .get("patchedAt")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| fail("缺少 patchedAt"))?;
    Ok(Manifest {
        schema: MANIFEST_SCHEMA,
        tool_version: tool_version.to_string(),
        mode: mode.to_string(),
        app_version: app_version.to_string(),
        original_sha256: obj["originalSha256"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        patched_sha256: obj["patchedSha256"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        backup_sha256: obj["backupSha256"].as_str().unwrap_or_default().to_string(),
        backup_file: backup_file.to_string(),
        modified_files,
        baseline_id: obj
            .get("baselineId")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        from_version: obj
            .get("fromVersion")
            .and_then(Value::as_str)
            .map(String::from),
        config_keys_changed: obj
            .get("configKeysChanged")
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default(),
        patched_at: patched_at.to_string(),
    })
}
