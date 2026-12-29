// tests/runtime_contract.rs v2.0.0
// 运行时注入脚本的构建标记、拼接结构与 JS 结构完整性契约测试（静态检查替代 JS 引擎执行）。

use antigravity_cn::inject_build::{
    build_core_script, build_preload_snippet, build_renderer_dict, build_renderer_script,
    build_translator_script,
};
use antigravity_cn::js_sanity::check_js_balance;
use antigravity_cn::locale::embedded_runtime;

#[test]
fn renderer_entry_keeps_two_inline_markers_and_is_short() {
    let runtime = embedded_runtime();
    assert_eq!(
        runtime
            .renderer_js
            .matches("/*__AGCN_RENDERER_FLAGS__*/")
            .count(),
        1
    );
    assert_eq!(
        runtime
            .renderer_js
            .matches("/*__AGCN_RENDERER_DOM__*/")
            .count(),
        1
    );
    assert!(runtime.renderer_js.lines().count() <= 20);
}

#[test]
fn translator_expands_html_marker_with_valid_structure() {
    let runtime = embedded_runtime();
    assert_eq!(
        runtime
            .translator_js
            .matches("/*__AGCN_TRANSLATOR_HTML__*/")
            .count(),
        1
    );
    let script = build_translator_script(&runtime).expect("构建 translator 失败");
    assert!(!script.contains("/*__AGCN_"));
    check_js_balance(&script).expect("translator 脚本结构应合法");
    assert!(script.contains("function createTranslator"));
    assert!(script.contains("function translateHtml"));
    assert!(script.contains("function translateDataUrl"));
}

#[test]
fn renderer_dom_keeps_dict_and_switch_markers() {
    let runtime = embedded_runtime();
    assert!(runtime
        .renderer_dom_js
        .contains("/*__AGCN_RENDERER_DICT__*/"));
    assert!(runtime.renderer_dom_js.contains("/*__AGCN_ENABLE_DOM__*/"));
}

#[test]
fn core_template_keeps_three_build_markers() {
    let runtime = embedded_runtime();
    assert!(runtime.core_js.contains("/*__AGCN_MAIN_DICT__*/"));
    assert!(runtime.core_js.contains("/*__AGCN_RENDERER_DICT__*/"));
    assert!(runtime.core_js.contains("/*__AGCN_RENDERER_SCRIPT__*/"));
}

#[test]
fn combined_flags_and_dom_script_is_balanced() {
    let runtime = embedded_runtime();
    let merged = format!(
        "{}\n{}\n",
        runtime.renderer_flags_js.trim(),
        runtime.renderer_dom_js.trim()
    );
    check_js_balance(&merged).expect("合并脚本结构应合法");
    assert!(merged.contains("enable-i18n"));
    assert!(merged.contains("data-agy-i18n-skip"));
}

#[test]
fn expanded_renderer_and_core_scripts_are_balanced_and_markers_consumed() {
    let runtime = embedded_runtime();
    assert!(runtime
        .renderer_dom_js
        .contains("/*__AGCN_RENDERER_DICT__*/{}"));
    assert!(runtime
        .renderer_dom_js
        .contains("/*__AGCN_ENABLE_DOM__*/true"));
    assert!(runtime.core_js.contains("/*__AGCN_MAIN_DICT__*/[]"));
    assert!(runtime.core_js.contains("/*__AGCN_RENDERER_DICT__*/[]"));
    assert!(runtime.core_js.contains("/*__AGCN_RENDERER_SCRIPT__*/\"\""));
    let dict = build_renderer_dict().expect("构建渲染层词典失败");
    assert!(dict.contains_key("System Settings"));
    let renderer_script = build_renderer_script(&runtime, &dict).expect("构建渲染脚本失败");
    assert!(!renderer_script.contains("/*__AGCN_"));
    check_js_balance(&renderer_script).expect("渲染脚本结构应合法");
    let core = build_core_script(&runtime, &dict, &renderer_script).expect("构建 core 脚本失败");
    assert!(!core.contains("/*__AGCN_"));
    check_js_balance(&core).expect("core 脚本结构应合法");
    assert!(renderer_script.contains("enable-i18n"));
    assert!(core.contains("[\"System Settings\",\"系统设置\"]"));
}

#[test]
fn preload_snippet_inlines_renderer_script_without_relative_require() {
    let runtime = embedded_runtime();
    let dict = build_renderer_dict().unwrap();
    let renderer_script = build_renderer_script(&runtime, &dict).unwrap();
    let snippet = build_preload_snippet(&renderer_script).expect("构建 preload 片段失败");
    assert!(!snippet.contains("require(\"./"));
    assert!(!snippet.contains("require('./"));
    assert!(snippet.contains("electron.webFrame.executeJavaScript"));
    assert!(snippet.contains("agcn: L1/L3 注入装载"));
    assert!(snippet.contains("var script = "));
    assert!(!snippet.contains("/*__AGCN_"));
    check_js_balance(&snippet).expect("preload 片段结构应合法");
    // 内联字面量可被还原为主世界脚本
    let marker = "var script = ";
    let start = snippet.find(marker).unwrap() + marker.len();
    let end = snippet[start..].find(";\n").unwrap() + start;
    let literal = &snippet[start..end];
    let decoded: String = serde_json::from_str(literal).expect("内联字面量应为合法 JSON 字符串");
    assert_eq!(decoded, renderer_script);
}
