// src/review_lexicon.rs v2.0.1
// 词库人工终审辅助工具（T-M2-01）：可复现抽样、JSON 输出与 Markdown 渲染入口。

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub use crate::review_lexicon_data::{build_review_data, ReviewData};
pub use crate::review_lexicon_md::render_review_markdown;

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
