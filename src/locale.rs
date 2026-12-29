// src/locale.rs v2.0.0
// 编译期内嵌资产：默认词库、基线、注入运行时脚本全部由 include_str! 打包进单文件二进制。

use serde_json::Value;

pub const EMBEDDED_BASELINE: &str = include_str!("../manifests/baseline-2.43.1.json");
pub const EMBEDDED_RENDERER_EXTRA: &str = include_str!("../locales/zh-CN/renderer-extra.json");
pub const EMBEDDED_MAIN: &str = include_str!("../locales/zh-CN/main.json");
pub const EMBEDDED_GLOSSARY: &str = include_str!("../locales/zh-CN/glossary.json");
pub const EMBEDDED_WHITELIST: &str = include_str!("../locales/zh-CN/whitelist.json");

pub struct RuntimeAssets {
    pub renderer_js: &'static str,
    pub renderer_flags_js: &'static str,
    pub renderer_dom_js: &'static str,
    pub translator_js: &'static str,
    pub translator_html_js: &'static str,
    pub core_js: &'static str,
    pub main_js: &'static str,
    pub main_menu_js: &'static str,
    pub main_shell_js: &'static str,
}

pub fn embedded_runtime() -> RuntimeAssets {
    RuntimeAssets {
        renderer_js: include_str!("../runtime/renderer.js"),
        renderer_flags_js: include_str!("../runtime/renderer-flags.js"),
        renderer_dom_js: include_str!("../runtime/renderer-dom.js"),
        translator_js: include_str!("../runtime/translator.js"),
        translator_html_js: include_str!("../runtime/translator-html.js"),
        core_js: include_str!("../runtime/agy-i18n-core.js"),
        main_js: include_str!("../runtime/agy-i18n-main.js"),
        main_menu_js: include_str!("../runtime/main-menu.js"),
        main_shell_js: include_str!("../runtime/main-shell.js"),
    }
}

pub fn parse_locale_json(text: &str, basename: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|err| format!("无法读取词库文件：{basename}（{err}）"))
}

pub fn entries_of(doc: &Value) -> &[Value] {
    doc.get("entries")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}
