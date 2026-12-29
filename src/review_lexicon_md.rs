// src/review_lexicon_md.rs v2.0.1
// 词库审校 Markdown 渲染：输出审校进度清单与可复现抽样的对照表。

use crate::review_lexicon::{sample_entries, ReviewOptions};
use crate::review_lexicon_data::{filter_entries, text_field, ReviewData};
use serde_json::Value;
use std::collections::BTreeMap;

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
