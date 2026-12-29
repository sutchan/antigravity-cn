// src/asar_pack.rs v2.0.0
// asar 重打包：按原顺序重写 packed 条目偏移，新增/替换内容并生成合法 pickle 头部。

use crate::asar::{entry_number, entry_range, list_files, normalize_rel, ParsedAsar};
use crate::errors::{internal_error, PatchError};
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub fn pickle_header(header: &Value) -> Result<Vec<u8>, PatchError> {
    let json_bytes = serde_json::to_vec(header)
        .map_err(|err| internal_error(format!("asar 头部序列化失败：{err}")))?;
    let aligned_len = json_bytes.len().div_ceil(4) * 4;
    let payload_size = 4 + aligned_len;
    let header_pickle_size = 4 + payload_size;
    let mut out = vec![0u8; 8 + header_pickle_size];
    out[0..4].copy_from_slice(&4u32.to_le_bytes());
    out[4..8].copy_from_slice(&(header_pickle_size as u32).to_le_bytes());
    out[8..12].copy_from_slice(&(payload_size as u32).to_le_bytes());
    out[12..16].copy_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    out[16..16 + json_bytes.len()].copy_from_slice(&json_bytes);
    Ok(out)
}

fn get_entry_mut<'a>(header: &'a mut Value, rel: &str) -> Option<&'a mut Value> {
    let mut node = header;
    for part in rel.split('/') {
        node = node.get_mut("files")?.as_object_mut()?.get_mut(part)?;
    }
    Some(node)
}

fn ensure_parent_dirs<'a>(
    header: &'a mut Value,
    parts: &[&str],
    rel: &str,
) -> Result<&'a mut serde_json::Map<String, Value>, PatchError> {
    let parent_err = || internal_error(format!("新增路径的父级不是目录：{rel}"));
    let mut node = header;
    for part in &parts[..parts.len() - 1] {
        let files = node
            .get_mut("files")
            .and_then(Value::as_object_mut)
            .ok_or_else(parent_err)?;
        let child = files
            .entry((*part).to_string())
            .or_insert_with(|| json!({ "files": {} }));
        if child.get("files").map(Value::is_object) != Some(true) {
            return Err(parent_err());
        }
        node = child;
    }
    node.get_mut("files")
        .and_then(Value::as_object_mut)
        .ok_or_else(parent_err)
}

pub fn patch_asar_buffer(
    original: &[u8],
    parsed: &ParsedAsar,
    replace: &BTreeMap<String, Vec<u8>>,
    add: &BTreeMap<String, Vec<u8>>,
) -> Result<Vec<u8>, PatchError> {
    let mut new_header = parsed.header.clone();
    let original_files: Vec<(String, Value)> = list_files(&parsed.header)?
        .into_iter()
        .map(|(path, entry)| (path, entry.clone()))
        .collect();
    let by_path: BTreeMap<String, &Value> =
        original_files.iter().map(|(p, e)| (p.clone(), e)).collect();
    let mut new_data: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for (raw_rel, data) in replace {
        let rel = normalize_rel(raw_rel)?;
        let entry = by_path
            .get(&rel)
            .filter(|entry| entry.get("files").is_none())
            .ok_or_else(|| internal_error(format!("待替换文件不存在：{rel}")))?;
        if entry.get("unpacked").and_then(Value::as_bool) == Some(true) {
            return Err(internal_error(format!("不支持替换 unpacked 文件：{rel}")));
        }
        new_data.insert(rel, data.clone());
    }

    let mut added_paths = Vec::new();
    for (raw_rel, data) in add {
        let rel = normalize_rel(raw_rel)?;
        if by_path.contains_key(&rel) {
            return Err(internal_error(format!("新增文件已存在：{rel}")));
        }
        let parts: Vec<&str> = rel.split('/').collect();
        let files = ensure_parent_dirs(&mut new_header, &parts, &rel)?;
        let name = parts[parts.len() - 1];
        files.insert(name.to_string(), json!({ "size": data.len() }));
        added_paths.push(rel.clone());
        new_data.insert(rel, data.clone());
    }
    added_paths.sort();

    let mut packed: Vec<(String, i64)> = original_files
        .iter()
        .filter(|(_, entry)| entry.get("unpacked").and_then(Value::as_bool) != Some(true))
        .map(|(path, entry)| (path.clone(), entry_number(entry, "offset").unwrap_or(0)))
        .collect();
    packed.sort_by_key(|(_, offset)| *offset);
    let mut order: Vec<String> = packed.into_iter().map(|(path, _)| path).collect();
    order.extend(added_paths);

    let mut parts_out: Vec<Vec<u8>> = Vec::with_capacity(order.len());
    let mut offset: u64 = 0;
    for rel in &order {
        let data = match new_data.get(rel) {
            Some(data) => data.clone(),
            None => {
                let orig = by_path
                    .get(rel)
                    .ok_or_else(|| internal_error(format!("待替换文件不存在：{rel}")))?;
                let (start, end) = entry_range(parsed, orig, rel, original.len())?;
                original[start..end].to_vec()
            }
        };
        let out_entry = get_entry_mut(&mut new_header, rel)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| internal_error(format!("asar 条目缺失：{rel}")))?;
        let offset_value = match out_entry.get("offset") {
            Some(Value::Number(_)) => json!(offset),
            _ => json!(offset.to_string()),
        };
        out_entry.insert("offset".to_string(), offset_value);
        out_entry.insert("size".to_string(), json!(data.len()));
        offset += data.len() as u64;
        parts_out.push(data);
    }

    let header_buf = pickle_header(&new_header)?;
    let mut out = Vec::with_capacity(header_buf.len() + offset as usize);
    out.extend_from_slice(&header_buf);
    for part in parts_out {
        out.extend_from_slice(&part);
    }
    Ok(out)
}

pub fn create_asar_buffer(files: &BTreeMap<String, Vec<u8>>) -> Result<Vec<u8>, PatchError> {
    let empty_header = json!({ "files": {} });
    let parsed = ParsedAsar {
        header: empty_header,
        files_offset: 16,
    };
    let no_replace = BTreeMap::new();
    patch_asar_buffer(&[], &parsed, &no_replace, files)
}
