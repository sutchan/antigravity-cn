// src/asar.rs v2.0.0
// 纯 Rust 的 Electron asar 读取：解析头部、按需读取条目、定位偏移并做越界校验。

use crate::errors::{internal_error, verify_failed, PatchError};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct ParsedAsar {
    pub header: Value,
    pub files_offset: usize,
}

fn u32_at(buffer: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        buffer[offset],
        buffer[offset + 1],
        buffer[offset + 2],
        buffer[offset + 3],
    ])
}

pub fn parse_asar(buffer: &[u8]) -> Result<ParsedAsar, PatchError> {
    if buffer.len() < 16 {
        return Err(verify_failed("app.asar 文件过短或已损坏"));
    }
    if u32_at(buffer, 0) != 4 {
        return Err(verify_failed("app.asar 头部格式无效（缺少尺寸前缀）"));
    }
    let header_pickle_size = u32_at(buffer, 4) as usize;
    if header_pickle_size < 8 || header_pickle_size + 8 > buffer.len() {
        return Err(verify_failed("app.asar 头部长度越界"));
    }
    let payload_size = u32_at(buffer, 8) as usize;
    let str_len = u32_at(buffer, 12) as usize;
    if header_pickle_size != payload_size + 4 || payload_size < 4 || str_len > payload_size - 4 {
        return Err(verify_failed("app.asar 头部 pickle 结构无效"));
    }
    let header: Value = serde_json::from_slice(&buffer[16..16 + str_len])
        .map_err(|_| verify_failed("app.asar 头部 JSON 无法解析"))?;
    let has_files = header
        .get("files")
        .map(|files| files.is_object())
        .unwrap_or(false);
    if !header.is_object() || !has_files {
        return Err(verify_failed("app.asar 头部缺少 files 映射"));
    }
    Ok(ParsedAsar {
        header,
        files_offset: 8 + header_pickle_size,
    })
}

pub fn normalize_rel(rel: &str) -> Result<String, PatchError> {
    if rel.trim().is_empty() {
        return Err(internal_error("asar 路径不能为空"));
    }
    let replaced = rel.replace('\\', "/");
    let norm = replaced.trim_start_matches('/');
    if norm.is_empty()
        || norm
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(internal_error(format!("非法 asar 路径：{rel}")));
    }
    Ok(norm.to_string())
}

pub fn get_entry<'a>(header: &'a Value, rel: &str) -> Result<Option<&'a Value>, PatchError> {
    let norm = normalize_rel(rel)?;
    let mut node = header;
    for part in norm.split('/') {
        let files = match node.get("files").and_then(Value::as_object) {
            Some(files) => files,
            None => return Ok(None),
        };
        match files.get(part) {
            Some(next) => node = next,
            None => return Ok(None),
        }
    }
    Ok(Some(node))
}

pub fn list_files(header: &Value) -> Result<Vec<(String, &Value)>, PatchError> {
    fn walk<'a>(
        node: &'a Value,
        prefix: &str,
        out: &mut Vec<(String, &'a Value)>,
    ) -> Result<(), PatchError> {
        let Some(files) = node.get("files").and_then(Value::as_object) else {
            return Ok(());
        };
        for (name, child) in files {
            let rel = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            if child.get("files").map(Value::is_object).unwrap_or(false) {
                walk(child, &rel, out)?;
            } else if child.is_object() {
                out.push((rel, child));
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(header, "", &mut out)?;
    Ok(out)
}

pub fn entry_number(entry: &Value, key: &str) -> Option<i64> {
    match entry.get(key) {
        Some(Value::Number(num)) => num.as_i64().or_else(|| {
            num.as_f64()
                .filter(|f| f.fract() == 0.0 && *f >= i64::MIN as f64 && *f <= i64::MAX as f64)
                .map(|f| f as i64)
        }),
        Some(Value::String(text)) => text.trim().parse::<i64>().ok(),
        _ => None,
    }
}

pub fn entry_range(
    parsed: &ParsedAsar,
    entry: &Value,
    rel: &str,
    buffer_len: usize,
) -> Result<(usize, usize), PatchError> {
    let invalid = || verify_failed(format!("app.asar 条目偏移越界：{rel}"));
    let offset = entry_number(entry, "offset").ok_or_else(invalid)?;
    let size = entry_number(entry, "size").ok_or_else(invalid)?;
    if offset < 0 || size < 0 {
        return Err(invalid());
    }
    let start = (parsed.files_offset as u64)
        .checked_add(offset as u64)
        .filter(|value| *value <= usize::MAX as u64)
        .ok_or_else(invalid)? as usize;
    let end = (start as u64)
        .checked_add(size as u64)
        .filter(|value| *value <= usize::MAX as u64)
        .ok_or_else(invalid)? as usize;
    if start < parsed.files_offset || end > buffer_len {
        return Err(invalid());
    }
    Ok((start, end))
}

pub fn read_entry<'a>(
    buffer: &'a [u8],
    parsed: &ParsedAsar,
    rel: &str,
) -> Result<&'a [u8], PatchError> {
    let entry = get_entry(&parsed.header, rel)?
        .filter(|entry| entry.get("files").is_none())
        .ok_or_else(|| verify_failed(format!("app.asar 中缺少文件：{rel}")))?;
    if entry
        .get("unpacked")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Err(verify_failed(format!(
            "不支持直接读取 unpacked 文件：{rel}"
        )));
    }
    let (start, end) = entry_range(parsed, entry, rel, buffer.len())?;
    Ok(&buffer[start..end])
}

pub fn read_asar_package_version(buffer: &[u8], parsed: &ParsedAsar) -> Option<String> {
    let raw = read_entry(buffer, parsed, "package.json").ok()?;
    let pkg: Value = serde_json::from_slice(raw).ok()?;
    let version = pkg.get("version").and_then(Value::as_str)?;
    if version.is_empty() {
        None
    } else {
        Some(version.to_string())
    }
}
