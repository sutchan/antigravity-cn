// src/review_lexicon.rs v2.0.0
// 词库人工终审辅助工具（T-M2-01）：按状态/模块筛选并生成可复现抽样的 en/zh 对照表与审校进度清单。

use serde_json::{json, Map, Value};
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

#[derive(Debug, Clone)]
pub struct ReviewOptions {
    pub kind: String,
    pub module: Option<String>,
    pub status: Option<String>,
    pub sample: usize,
    pub seed: u32,
}

impl Default for ReviewOptions {
    fn default() -> Self {
        Self {
            kind: "all".to_string(),
            module: None,
            status: None,
            sample: 15,
            seed: 2026_1226,
        }
    }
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

fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state.wrapping_add(0x6d2b_79f5);
        let mut t = (state ^ (state >> 15)).wrapping_mul(state | 1);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4_294_967_296.0
    }
}

fn sort_key(entry: &Value) -> String {
    if let Some(key) = entry.get("key").and_then(Value::as_str) {
        return key.to_string();
    }
    entry
        .get("en")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

// 按 key 排序后用固定种子洗牌，保证同参数结果可复现
pub fn sample_entries(entries: &[Value], count: usize, seed: u32) -> Vec<Value> {
    let mut sorted = entries.to_vec();
    sorted.sort_by_key(sort_key);
    if count == 0 || count >= sorted.len() {
        return sorted;
    }
    let mut rand = mulberry32(seed);
    let mut i = sorted.len() - 1;
    while i > 0 {
        let j = (rand() * ((i + 1) as f64)).floor() as usize;
        sorted.swap(i, j);
        i -= 1;
    }
    sorted.truncate(count);
    sorted
}

fn text_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

fn cell(value: &Value, key: &str) -> String {
    text_field(value, key)
        .replace('|', "\\|")
        .replace("\r\n", " ")
        .replace('\n', " ")
}

fn status_line(label: &str, counts: &BTreeMap<String, usize>) -> String {
    let parts: Vec<String> = counts.iter().map(|(k, v)| format!("{k} {v}")).collect();
    let joined = if parts.is_empty() {
        "0".to_string()
    } else {
        parts.join(" / ")
    };
    format!("- {label}：{joined}")
}

type FilteredEntries = (Option<Vec<Value>>, Option<Vec<Value>>, Option<Vec<Value>>);

fn filter_entries(data: &ReviewData, options: &ReviewOptions) -> FilteredEntries {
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

pub fn render_review_markdown(data: &ReviewData, options: &ReviewOptions) -> String {
    let (main, renderer, glossary) = filter_entries(data, options);
    let mut scope_parts = vec![format!("范围：kind={}", options.kind)];
    if let Some(module) = &options.module {
        scope_parts.push(format!("module={module}"));
    }
    if let Some(status) = &options.status {
        scope_parts.push(format!("status={status}"));
    }
    scope_parts.push(format!("sample={}（0 表示全部）", options.sample));
    scope_parts.push(format!("seed={}", options.seed));
    let scope_note = scope_parts.join("，");
    let mut lines: Vec<String> = vec![
        "# 词库人工终审对照表（T-M2-01）".to_string(),
        String::new(),
        format!("> {scope_note}。审校流程见 `docs/glossary.md` 与 `docs/requirements.md` §10 第 4 条；"),
        "> 逐条确认后把对应条目 `status` 从 `ai-reviewed` 改为 `reviewed`，再运行 `agcn validate` 复核。".to_string(),
        String::new(),
        "## 审校进度清单".to_string(),
        String::new(),
        status_line("main.json", &data.main_status),
    ];
    for (module, count) in &data.main_modules {
        lines.push(format!("  - 模块 {module}：{count} 条"));
    }
    lines.push(status_line("renderer-extra.json", &data.renderer_status));
    lines.push(status_line("glossary.json", &data.glossary_status));
    lines.push(String::new());
    if let Some(entries) = &main {
        let rows = sample_entries(entries, options.sample, options.seed);
        lines.push(format!(
            "## 主进程词库（main.json）抽样 {} / {} 条",
            rows.len(),
            entries.len()
        ));
        lines.push(String::new());
        lines.push("| 审校 | key | module | 英文 | 中文 | 说明 | 状态 |".to_string());
        lines.push("| --- | --- | --- | --- | --- | --- | --- |".to_string());
        for entry in &rows {
            lines.push(format!(
                "| [ ] | `{}` | {} | {} | {} | {} | {} |",
                cell(entry, "key"),
                cell(entry, "module"),
                cell(entry, "en"),
                cell(entry, "zh"),
                cell(entry, "note"),
                cell(entry, "status")
            ));
        }
        lines.push(String::new());
    }
    if let Some(entries) = &renderer {
        let rows = sample_entries(entries, options.sample, options.seed);
        lines.push(format!(
            "## 渲染层词库（renderer-extra.json）抽样 {} / {} 条",
            rows.len(),
            entries.len()
        ));
        lines.push(String::new());
        lines.push("| 审校 | key / 英文 | 中文 | 位置 | 状态 |".to_string());
        lines.push("| --- | --- | --- | --- | --- |".to_string());
        for entry in &rows {
            lines.push(format!(
                "| [ ] | {} | {} | {} | {} |",
                cell(entry, "en"),
                cell(entry, "zh"),
                cell(entry, "location"),
                cell(entry, "status")
            ));
        }
        lines.push(String::new());
    }
    if let Some(terms) = &glossary {
        let rows = sample_entries(terms, options.sample, options.seed);
        lines.push(format!(
            "## 术语表（glossary.json）抽样 {} / {} 条",
            rows.len(),
            terms.len()
        ));
        lines.push(String::new());
        lines.push("| 审校 | 英文 | 中文 | 保留英文 | 说明 | 状态 |".to_string());
        lines.push("| --- | --- | --- | --- | --- | --- |".to_string());
        for term in &rows {
            let keep = if term
                .get("keepEnglish")
                .and_then(Value::as_bool)
                .unwrap_or(false)
            {
                "是"
            } else {
                "否"
            };
            lines.push(format!(
                "| [ ] | {} | {} | {} | {} | {} |",
                cell(term, "en"),
                cell(term, "zh"),
                keep,
                cell(term, "note"),
                cell(term, "status")
            ));
        }
        lines.push(String::new());
    }
    format!("{}\n", lines.join("\n"))
}

fn counts_value(counts: &BTreeMap<String, usize>) -> Value {
    let mut map = Map::new();
    for (key, value) in counts {
        map.insert(key.clone(), json!(value));
    }
    Value::Object(map)
}

pub fn review_json(
    data: &ReviewData,
    options: &ReviewOptions,
    format: &str,
    out: Option<&str>,
) -> Value {
    let options_value = json!({
        "kind": options.kind,
        "sample": options.sample,
        "seed": options.seed,
        "format": format,
        "out": out,
        "module": options.module,
        "status": options.status,
    });
    let data_value = json!({
        "main": {
            "entries": data.main_entries,
            "status": counts_value(&data.main_status),
            "modules": counts_value(&data.main_modules),
        },
        "renderer": {
            "entries": data.renderer_entries,
            "status": counts_value(&data.renderer_status),
        },
        "glossary": {
            "terms": data.glossary_terms,
            "status": counts_value(&data.glossary_status),
            "conventions": data.glossary_conventions,
        },
    });
    json!({ "options": options_value, "data": data_value })
}
