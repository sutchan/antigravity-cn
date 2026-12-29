// src/inject_build.rs v2.0.1
// 词库与运行时注入脚本构建：把分段子脚本内联为单段主世界脚本，并生成补丁 asar 变更集。
// full 模式额外注入主进程壳层模块、锚点调用与定点字面量本地化；仅使用编译期内嵌资产。

use crate::errors::{incompatible, PatchError};
use crate::locale::{
    entries_of, parse_locale_json, RuntimeAssets, EMBEDDED_MAIN, EMBEDDED_RENDERER_EXTRA,
};
use serde_json::{Map, Value};

pub use crate::inject_main::{build_main_shell_script, inject_main_shell};
pub use crate::inject_patch::build_patched_asar;

pub(crate) fn json_string(value: &impl serde::Serialize) -> Result<String, PatchError> {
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
