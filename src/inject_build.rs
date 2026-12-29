// src/inject_build.rs v2.0.0
// 词库与运行时注入脚本构建：把分段子脚本内联为单段主世界脚本，并生成补丁 asar 变更集。
// full 模式额外注入主进程壳层模块、锚点调用与定点字面量本地化；仅使用编译期内嵌资产。

use crate::asar::{read_entry, ParsedAsar};
use crate::asar_pack::patch_asar_buffer;
use crate::baseline::Anchors;
use crate::errors::{incompatible, PatchError};
use crate::locale::{
    embedded_runtime, entries_of, parse_locale_json, RuntimeAssets, EMBEDDED_MAIN,
    EMBEDDED_RENDERER_EXTRA,
};
use crate::main_literals::apply_main_literals;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

fn json_string(value: &impl serde::Serialize) -> Result<String, PatchError> {
    serde_json::to_string(value)
        .map_err(|err| incompatible(format!("注入脚本 JSON 序列化失败：{err}")))
}

pub fn build_renderer_dict() -> Result<Map<String, Value>, PatchError> {
    let doc =
        parse_locale_json(EMBEDDED_RENDERER_EXTRA, "renderer-extra.json").map_err(incompatible)?;
    let mut dict = Map::new();
    for entry in entries_of(&doc) {
        let Some(en) = entry.get("en").and_then(Value::as_str) else {
            continue;
        };
        let Some(zh) = entry.get("zh").and_then(Value::as_str) else {
            continue;
        };
        if en != zh {
            dict.insert(en.to_string(), Value::String(zh.to_string()));
        }
    }
    Ok(dict)
}

pub fn build_main_pairs() -> Result<Vec<[String; 2]>, PatchError> {
    let doc = parse_locale_json(EMBEDDED_MAIN, "main.json").map_err(incompatible)?;
    Ok(entries_of(&doc)
        .iter()
        .filter_map(|entry| {
            let en = entry.get("en").and_then(Value::as_str)?;
            let zh = entry.get("zh").and_then(Value::as_str)?;
            (en != zh).then(|| [en.to_string(), zh.to_string()])
        })
        .collect())
}

fn replace_once(
    text: &str,
    marker: &str,
    replacement: &str,
    label: &str,
) -> Result<String, PatchError> {
    if text.matches(marker).count() != 1 {
        return Err(incompatible(format!("运行时脚本缺少或重复标记：{label}")));
    }
    Ok(text.replacen(marker, replacement, 1))
}

pub fn build_renderer_script(
    runtime: &RuntimeAssets,
    dict: &Map<String, Value>,
) -> Result<String, PatchError> {
    let dict_text = json_string(dict)?;
    let dom = replace_once(
        runtime.renderer_dom_js,
        "/*__AGCN_RENDERER_DICT__*/{}",
        &dict_text,
        "renderer-dom 词典",
    )?;
    let dom = replace_once(
        &dom,
        "/*__AGCN_ENABLE_DOM__*/true",
        "true",
        "renderer-dom 开关",
    )?;
    let flags = replace_once(
        runtime.renderer_js,
        "/*__AGCN_RENDERER_FLAGS__*/",
        runtime.renderer_flags_js,
        "renderer 入口 flags",
    )?;
    replace_once(
        &flags,
        "/*__AGCN_RENDERER_DOM__*/",
        &dom,
        "renderer 入口 dom",
    )
}

pub fn build_core_script(
    runtime: &RuntimeAssets,
    dict: &Map<String, Value>,
    renderer_script: &str,
) -> Result<String, PatchError> {
    let main_pairs = json_string(&build_main_pairs()?)?;
    let renderer_pairs: Vec<(&String, &Value)> = dict.iter().collect();
    let renderer_pairs_json = json_string(&renderer_pairs)?;
    let script_literal = json_string(&renderer_script)?;
    let with_main = replace_once(
        runtime.core_js,
        "/*__AGCN_MAIN_DICT__*/[]",
        &main_pairs,
        "core 主进程词条",
    )?;
    let with_renderer = replace_once(
        &with_main,
        "/*__AGCN_RENDERER_DICT__*/[]",
        &renderer_pairs_json,
        "core 渲染层词条",
    )?;
    replace_once(
        &with_renderer,
        "/*__AGCN_RENDERER_SCRIPT__*/\"\"",
        &script_literal,
        "core 主世界脚本",
    )
}

pub fn build_translator_script(runtime: &RuntimeAssets) -> Result<String, PatchError> {
    replace_once(
        runtime.translator_js,
        "/*__AGCN_TRANSLATOR_HTML__*/",
        runtime.translator_html_js,
        "translator HTML 支持",
    )
}

pub fn build_preload_snippet(renderer_script: &str) -> Result<String, PatchError> {
    // preload 运行在 sandbox 模式，不能 require 相对模块，故把主世界脚本字面量直接内联进 preload
    let script_literal = json_string(&renderer_script)?;
    Ok(format!(
        "\n// ---- agcn: L1/L3 注入装载（可逆补丁锚点，失败静默降级）----\n;(function () {{\n  \"use strict\";\n  try {{\n    var script = {script_literal};\n    if (script) {{\n      var electron = require(\"electron\");\n      if (electron && electron.webFrame && typeof electron.webFrame.executeJavaScript === \"function\") {{\n        var promise = electron.webFrame.executeJavaScript(script);\n        if (promise && typeof promise.catch === \"function\") promise.catch(function () {{}});\n      }}\n    }}\n  }} catch (_) {{}}\n}})();\n"
    ))
}

pub fn build_main_shell_script(runtime: &RuntimeAssets) -> Result<String, PatchError> {
    let main_pairs = json_string(&build_main_pairs()?)?;
    replace_once(
        runtime.main_js,
        "/*__AGCN_MAIN_PAIRS__*/[]",
        &main_pairs,
        "main 壳层主进程词条",
    )
}

fn replace_unique(
    text: &str,
    anchor: &str,
    replacement: &str,
    label: &str,
) -> Result<String, PatchError> {
    if anchor.is_empty() || text.matches(anchor).count() != 1 {
        return Err(incompatible(format!("主进程锚点缺失或重复：{label}")));
    }
    Ok(text.replacen(anchor, replacement, 1))
}

pub fn inject_main_shell(main_text: &str, anchors: &Anchors) -> Result<String, PatchError> {
    let early = anchors
        .main_js_early_hook
        .as_deref()
        .filter(|anchor| !anchor.is_empty());
    let setup = Some(anchors.main_js_setup_call.as_str()).filter(|anchor| !anchor.is_empty());
    let (Some(early), Some(setup)) = (early, setup) else {
        return Err(incompatible("应用适配基线缺少主进程壳层注入锚点"));
    };
    if main_text.contains("agcn: L2 主进程壳层装载")
        || main_text.contains("agcn: L2 菜单本地化应用")
    {
        return Err(incompatible("app.asar 主进程已包含壳层注入，拒绝重复补丁"));
    }
    let early_hook = format!(
        "{early}\n// agcn: L2 主进程壳层装载（可逆补丁锚点，失败静默降级）\ntry {{ require(\"./agy-i18n-main.js\").install(); }} catch (_) {{}}"
    );
    let with_early = replace_unique(main_text, early, &early_hook, "主进程早期装载锚点")?;
    let indent = match with_early.find(setup) {
        Some(index) => {
            let line_start = with_early[..index]
                .rfind('\n')
                .map(|pos| pos + 1)
                .unwrap_or(0);
            with_early[line_start..]
                .chars()
                .take_while(|ch| *ch == ' ' || *ch == '\t')
                .collect::<String>()
        }
        None => String::new(),
    };
    let setup_hook = format!(
        "{setup}\n{indent}// agcn: L2 菜单本地化应用（幂等，失败静默降级）\n{indent}try {{ require(\"./agy-i18n-main.js\").applyMenu(); }} catch (_) {{}}"
    );
    replace_unique(&with_early, setup, &setup_hook, "主进程菜单调用锚点")
}

pub fn build_patched_asar(
    asar_buffer: &[u8],
    parsed: &ParsedAsar,
    mode: &str,
    anchors: &Anchors,
) -> Result<Vec<u8>, PatchError> {
    if mode != "minimal" && mode != "full" {
        return Err(incompatible(format!("不支持的安装模式：{mode}")));
    }
    let runtime = embedded_runtime();
    let preload =
        String::from_utf8_lossy(read_entry(asar_buffer, parsed, "dist/preload.js")?).to_string();
    if preload.contains("agcn: L1/L3 注入装载") {
        return Err(incompatible("app.asar 已包含注入装载，拒绝重复补丁"));
    }
    let dict = build_renderer_dict()?;
    let renderer_script = build_renderer_script(&runtime, &dict)?;
    let core_script = build_core_script(&runtime, &dict, &renderer_script)?;
    let translator_script = build_translator_script(&runtime)?;
    let mut replace = BTreeMap::new();
    let mut preload_out = preload;
    preload_out.push_str(&build_preload_snippet(&renderer_script)?);
    replace.insert("dist/preload.js".to_string(), preload_out.into_bytes());
    let mut add = BTreeMap::new();
    add.insert(
        "dist/agy-i18n-translator.js".to_string(),
        translator_script.into_bytes(),
    );
    add.insert(
        "dist/agy-i18n-core.js".to_string(),
        core_script.into_bytes(),
    );
    if mode == "full" {
        let main_text =
            String::from_utf8_lossy(read_entry(asar_buffer, parsed, "dist/main.js")?).to_string();
        let injected = inject_main_shell(&main_text, anchors)?;
        replace.insert("dist/main.js".to_string(), injected.into_bytes());
        add.insert(
            "dist/agy-i18n-main.js".to_string(),
            build_main_shell_script(&runtime)?.into_bytes(),
        );
        add.insert(
            "dist/agy-i18n-main-menu.js".to_string(),
            runtime.main_menu_js.as_bytes().to_vec(),
        );
        add.insert(
            "dist/agy-i18n-main-shell.js".to_string(),
            runtime.main_shell_js.as_bytes().to_vec(),
        );
        apply_main_literals(asar_buffer, parsed, &mut replace)?;
    }
    patch_asar_buffer(asar_buffer, parsed, &replace, &add)
}
