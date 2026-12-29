// src/main_literals.rs v2.0.0
// full 模式主进程定点字面量本地化：按主进程词库替换通知标题与托盘状态文案。
// 每个目标文件与字面量必须唯一存在，缺失或重复即拒绝写入。

use crate::asar::read_entry;
use crate::asar::ParsedAsar;
use crate::errors::incompatible;
use crate::locale::{entries_of, parse_locale_json, EMBEDDED_MAIN};
use std::collections::BTreeMap;

const TARGETS: [(&str, &[(&str, &str)]); 2] = [
    (
        "dist/computer/computerTray.js",
        &[
            (
                "'An agent needs your confirmation'",
                "An agent needs your confirmation",
            ),
            (
                "'An agent needs your permission'",
                "An agent needs your permission",
            ),
        ],
    ),
    (
        "dist/computer/desktopTrayController.js",
        &[
            (
                "needs_confirmation: 'Needs confirmation'",
                "Needs confirmation",
            ),
            ("needs_permission: 'Needs permission'", "Needs permission"),
            ("in_control: \"You're in control\"", "You're in control"),
            ("working: 'Working'", "Working"),
        ],
    ),
];

fn zh_of<'a>(
    entries: &'a [serde_json::Value],
    en: &str,
) -> Result<&'a str, crate::errors::PatchError> {
    let hit = entries.iter().find(|entry| {
        entry.get("en").and_then(serde_json::Value::as_str) == Some(en)
            && entry
                .get("zh")
                .and_then(serde_json::Value::as_str)
                .map(|zh| zh != en)
                .unwrap_or(false)
    });
    let Some(entry) = hit else {
        return Err(incompatible(format!("主进程词库缺少字面量译文：{en}")));
    };
    let zh = entry
        .get("zh")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default();
    if zh.contains('\'') || zh.contains('"') {
        return Err(incompatible(format!(
            "主进程字面量译文含引号，拒绝替换：{en}"
        )));
    }
    Ok(zh)
}

pub fn apply_main_literals(
    asar_buffer: &[u8],
    parsed: &ParsedAsar,
    replace: &mut BTreeMap<String, Vec<u8>>,
) -> Result<(), crate::errors::PatchError> {
    let doc = parse_locale_json(EMBEDDED_MAIN, "main.json").map_err(incompatible)?;
    let entries = entries_of(&doc);
    for (file, sources) in TARGETS {
        let raw = read_entry(asar_buffer, parsed, file)
            .map_err(|_| incompatible(format!("主进程字面量目标文件缺失：{file}")))?;
        let mut text = String::from_utf8_lossy(raw).into_owned();
        for (source, en) in sources {
            let zh = zh_of(entries, en)?;
            if text.matches(source).count() != 1 {
                return Err(incompatible(format!("主进程字面量缺失或重复：{en}")));
            }
            // Rust 的 replacen 不做 $ 展开，天然避免译文含 $& 等模式破坏生成代码
            text = text.replacen(source, &source.replacen(en, zh, 1), 1);
        }
        replace.insert(file.to_string(), text.into_bytes());
    }
    Ok(())
}
