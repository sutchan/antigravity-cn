// src/audit.rs v2.0.1
// M4 剩余边界静态审计（T-M4-01 可自动化部分）：核对系统 UI 类别词库覆盖与主进程注入符号存在性。
// 仅静态检查，不代表真实桌面交互验收；剩余人工边界仍以 docs/testing.md 为准。

use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub use crate::audit_const::{Category, CATEGORIES, HOOK_NEEDLES};
pub use crate::audit_text::render_audit_text;

fn read_json(root: &Path, rel: &str) -> Result<Value, String> {
    let full = root.join(rel);
    let text = fs::read_to_string(&full).map_err(|err| format!("无法读取 {rel}：{err}"))?;
    serde_json::from_str(&text).map_err(|err| format!("无法解析 {rel}：{err}"))
}

fn entries_of(doc: &Value) -> Result<&[Value], String> {
    doc.get("entries")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| "词库缺少 entries 数组".to_string())
}

fn audit_category(category: &Category, main: &[Value], renderer: &[Value]) -> Value {
    let source = if category.dict == "main" {
        main
    } else {
        renderer
    };
    let pattern = category
        .en_pattern
        .map(|p| Regex::new(p).expect("审计正则恒合法"));
    let entries: Vec<&Value> = source
        .iter()
        .filter(|entry| {
            if let Some(modules) = category.modules {
                let module = entry.get("module").and_then(Value::as_str).unwrap_or("");
                modules.contains(&module)
            } else if let Some(re) = &pattern {
                let en = entry.get("en").and_then(Value::as_str).unwrap_or("");
                re.is_match(en)
            } else {
                false
            }
        })
        .collect();
    let unreviewed = entries
        .iter()
        .filter(|entry| entry.get("status").and_then(Value::as_str) == Some("ai-reviewed"))
        .count();
    let translated = entries
        .iter()
        .filter(|entry| {
            entry
                .get("zh")
                .and_then(Value::as_str)
                .map(|zh| !zh.trim().is_empty())
                .unwrap_or(false)
        })
        .count();
    let status = if !entries.is_empty() && translated == entries.len() {
        "static-covered"
    } else {
        "missing"
    };
    let examples: Vec<String> = entries
        .iter()
        .take(3)
        .map(|entry| {
            format!(
                "{} → {}",
                entry.get("en").and_then(Value::as_str).unwrap_or(""),
                entry.get("zh").and_then(Value::as_str).unwrap_or("")
            )
        })
        .collect();
    json!({
        "id": category.id,
        "label": category.label,
        "taskRefs": category.task_refs,
        "dictionary": if category.dict == "main" { "locales/zh-CN/main.json" } else { "locales/zh-CN/renderer-extra.json" },
        "total": entries.len(),
        "translated": translated,
        "unreviewed": unreviewed,
        "status": status,
        "examples": examples,
    })
}

pub fn audit_boundaries(root: &Path) -> Result<Value, String> {
    let main_doc = read_json(root, "locales/zh-CN/main.json")?;
    let renderer_doc = read_json(root, "locales/zh-CN/renderer-extra.json")?;
    let main = entries_of(&main_doc)?;
    let renderer = entries_of(&renderer_doc)?;
    let categories: Vec<Value> = CATEGORIES
        .iter()
        .map(|category| audit_category(category, main, renderer))
        .collect();
    let mut file_cache: HashMap<&str, String> = HashMap::new();
    let mut hooks: Vec<Value> = Vec::new();
    for (id, file, needle) in HOOK_NEEDLES {
        let content = file_cache
            .entry(file)
            .or_insert_with(|| fs::read_to_string(root.join(file)).unwrap_or_default());
        hooks.push(json!({
            "id": id,
            "file": file,
            "needle": needle,
            "ok": content.contains(needle),
        }));
    }
    let categories_covered = categories
        .iter()
        .filter(|item| item.get("status").and_then(Value::as_str) == Some("static-covered"))
        .count();
    let hooks_ok = hooks
        .iter()
        .filter(|item| item.get("ok").and_then(Value::as_bool) == Some(true))
        .count();
    let unreviewed_entries = main
        .iter()
        .chain(renderer.iter())
        .filter(|entry| entry.get("status").and_then(Value::as_str) == Some("ai-reviewed"))
        .count();
    Ok(json!({
        "tool": "audit-boundaries",
        "scope": "static-only",
        "note": "仅静态核对词库覆盖与运行时注入符号存在性，不代表真实桌面交互验收；真实系统对话框、托盘点击/通知、SSH/远程/设备授权、WSL 与登录态设置页仍未验证（docs/testing.md §2.3/§2.5）。",
        "categories": categories,
        "hooks": hooks,
        "summary": {
            "categoriesTotal": categories.len(),
            "categoriesCovered": categories_covered,
            "hooksTotal": hooks.len(),
            "hooksOk": hooks_ok,
            "unreviewedEntries": unreviewed_entries,
            "passed": categories_covered == CATEGORIES.len() && hooks_ok == HOOK_NEEDLES.len(),
        },
    }))
}
