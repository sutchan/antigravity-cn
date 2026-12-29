// src/review_lexicon_data.rs v2.0.1
// 词库审校数据加载与筛选：读取四份词库并按 kind/module/status 过滤。

use crate::review_lexicon::ReviewOptions;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ReviewData {
    pub main_entries: Vec<Value>,
    pub main_status: BTreeMap<String, usize>,
    pub main_modules: BTreeMap<String, usize>,
    pub renderer_entries: Vec<Value>,
    pub renderer_status: BTreeMap<String, usize>,
    pub glossary_terms: Vec<Value>,
    pub glossary_status: BTreeMap<String, usize>,
    pub glossary_conventions: Vec<Value>,
}

fn read_json(root: &Path, rel: &str) -> Result<Value, String> {
    let full = root.join(rel);
    let text = fs::read_to_string(&full).map_err(|err| format!("无法读取 {rel}：{err}"))?;
    serde_json::from_str(&text).map_err(|err| format!("无法解析 {rel}：{err}"))
}

fn count_by(items: &[Value], key: &str) -> BTreeMap<String, usize> {
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for item in items {
        let value = item
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or("undefined")
            .to_string();
        *out.entry(value).or_insert(0) += 1;
    }
    out
}

fn array_field<'a>(value: &'a Value, key: &str, rel: &str) -> Result<&'a [Value], String> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("{rel} 缺少 {key} 数组"))
}

pub fn build_review_data(root: &Path) -> Result<ReviewData, String> {
    let main = read_json(root, "locales/zh-CN/main.json")?;
    let renderer = read_json(root, "locales/zh-CN/renderer-extra.json")?;
    let glossary = read_json(root, "locales/zh-CN/glossary.json")?;
    let main_entries = array_field(&main, "entries", "main.json")?.to_vec();
    let renderer_entries = array_field(&renderer, "entries", "renderer-extra.json")?.to_vec();
    let glossary_terms = array_field(&glossary, "terms", "glossary.json")?.to_vec();
    let glossary_conventions = glossary
        .get("conventions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(ReviewData {
        main_status: count_by(&main_entries, "status"),
        main_modules: count_by(&main_entries, "module"),
        main_entries,
        renderer_status: count_by(&renderer_entries, "status"),
        renderer_entries,
        glossary_status: count_by(&glossary_terms, "status"),
        glossary_terms,
        glossary_conventions,
    })
}

pub(crate) fn text_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

type FilteredEntries = (Option<Vec<Value>>, Option<Vec<Value>>, Option<Vec<Value>>);

pub(crate) fn filter_entries(data: &ReviewData, options: &ReviewOptions) -> FilteredEntries {
    let kind = options.kind.as_str();
    let mut main = None;
    let mut renderer = None;
    let mut glossary = None;
    if kind == "all" || kind == "main" {
        let entries: Vec<Value> = data
            .main_entries
            .iter()
            .filter(|entry| {
                options
                    .module
                    .as_deref()
                    .map(|m| text_field(entry, "module") == m)
                    .unwrap_or(true)
                    && options
                        .status
                        .as_deref()
                        .map(|s| text_field(entry, "status") == s)
                        .unwrap_or(true)
            })
            .cloned()
            .collect();
        main = Some(entries);
    }
    if kind == "all" || kind == "renderer" {
        let entries: Vec<Value> = data
            .renderer_entries
            .iter()
            .filter(|entry| {
                options
                    .status
                    .as_deref()
                    .map(|s| text_field(entry, "status") == s)
                    .unwrap_or(true)
            })
            .cloned()
            .collect();
        renderer = Some(entries);
    }
    if kind == "all" || kind == "glossary" {
        let terms: Vec<Value> = data
            .glossary_terms
            .iter()
            .filter(|term| {
                options
                    .status
                    .as_deref()
                    .map(|s| text_field(term, "status") == s)
                    .unwrap_or(true)
            })
            .cloned()
            .collect();
        glossary = Some(terms);
    }
    (main, renderer, glossary)
}
