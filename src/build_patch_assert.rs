// src/build_patch_assert.rs v2.0.1
// 合成夹具补丁 asar 断言：标记消费、JS 结构、必需文件与模式差异检查。

use crate::asar::{list_files, parse_asar, read_entry};
use crate::errors::{internal_error, PatchError};
use crate::hash::sha256_buffer;
use crate::js_sanity::check_js_balance;
use serde_json::{json, Value};
use std::collections::HashSet;

fn count_matches(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        0
    } else {
        text.matches(needle).count()
    }
}

pub(crate) struct BuiltMode {
    pub(crate) report: Value,
    pub(crate) original_bytes: usize,
}

pub(crate) fn assert_built_asar(
    buffer: &[u8],
    mode: &str,
    original: &[u8],
    anchors: &crate::baseline::Anchors,
) -> Result<BuiltMode, PatchError> {
    let parsed = parse_asar(buffer)?;
    let entries = list_files(&parsed.header)?;
    let paths: HashSet<String> = entries.iter().map(|(path, _)| path.clone()).collect();
    let mut js_files_checked = 0usize;
    for (path, _) in &entries {
        if !path.ends_with(".js") {
            continue;
        }
        js_files_checked += 1;
        let text = String::from_utf8_lossy(read_entry(buffer, &parsed, path)?).into_owned();
        if text.contains("/*__AGCN_") {
            return Err(internal_error(format!("{mode} 残留构建标记：{path}")));
        }
        check_js_balance(&text)
            .map_err(|err| internal_error(format!("{mode} 脚本语法错误：{path}（{err}）")))?;
    }
    let main_text =
        String::from_utf8_lossy(read_entry(buffer, &parsed, "dist/main.js")?).into_owned();
    let mut required: Vec<&str> = vec![
        "dist/preload.js",
        "dist/agy-i18n-translator.js",
        "dist/agy-i18n-core.js",
    ];
    if mode == "minimal" {
        let expected = String::from_utf8_lossy(read_entry(
            original,
            &parse_asar(original)?,
            "dist/main.js",
        )?)
        .into_owned();
        if main_text != expected {
            return Err(internal_error("minimal 不应改写 dist/main.js"));
        }
        if paths.contains("dist/agy-i18n-main.js") {
            return Err(internal_error("minimal 不应新增主进程模块"));
        }
    } else {
        required.extend([
            "dist/main.js",
            "dist/agy-i18n-main.js",
            "dist/agy-i18n-main-menu.js",
            "dist/agy-i18n-main-shell.js",
            "dist/computer/computerTray.js",
            "dist/computer/desktopTrayController.js",
        ]);
        if let Some(early) = anchors.main_js_early_hook.as_deref() {
            if count_matches(&main_text, early) != 1 {
                return Err(internal_error("早期装载锚点应唯一"));
            }
        }
        if count_matches(&main_text, &anchors.main_js_setup_call) != 1 {
            return Err(internal_error("菜单调用锚点应唯一"));
        }
        if count_matches(&main_text, "agcn: L2 主进程壳层装载") != 1 {
            return Err(internal_error("主进程壳层装载标记应唯一"));
        }
        if count_matches(&main_text, "agcn: L2 菜单本地化应用") != 1 {
            return Err(internal_error("菜单本地化应用标记应唯一"));
        }
        let tray = String::from_utf8_lossy(read_entry(
            buffer,
            &parsed,
            "dist/computer/computerTray.js",
        )?)
        .into_owned();
        if !tray.contains("智能体需要您的确认") {
            return Err(internal_error("主进程字面量未本地化：computerTray.js"));
        }
    }
    for rel in &required {
        if !paths.contains(*rel) {
            return Err(internal_error(format!("{mode} 缺少文件：{rel}")));
        }
    }
    Ok(BuiltMode {
        report: json!({
            "originalSha256": sha256_buffer(original),
            "patchedSha256": sha256_buffer(buffer),
            "patchedBytes": buffer.len(),
            "jsFilesChecked": js_files_checked,
            "requiredFiles": required,
        }),
        original_bytes: original.len(),
    })
}
