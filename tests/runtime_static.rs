// tests/runtime_static.rs v2.0.4
// 注入运行时脚本与词库的静态契约：菜单/托盘/对话框/辅助页面钩子符号与关键译文存在性。
// 原 Node 合成沙箱行为测试在无 JS 引擎的纯 Rust 工具链下转为静态契约检查（见 docs/testing.md）。

use antigravity_cn::js_sanity::check_js_balance;
use antigravity_cn::locale::{
    embedded_runtime, parse_locale_json, EMBEDDED_MAIN, EMBEDDED_RENDERER_EXTRA,
};
use serde_json::Value;

fn entries(text: &str, basename: &str) -> Vec<Value> {
    let doc = parse_locale_json(text, basename).expect("解析词库失败");
    doc.get("entries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn assert_pair(entries: &[Value], en: &str, zh: &str) {
    let found = entries.iter().any(|entry| {
        entry.get("en").and_then(Value::as_str) == Some(en)
            && entry.get("zh").and_then(Value::as_str) == Some(zh)
    });
    assert!(found, "词库缺少译文：{en} → {zh}");
}

#[test]
fn runtime_scripts_contain_required_hook_symbols() {
    let runtime = embedded_runtime();
    for needle in [
        "showErrorBox",
        "\"showMessageBox\"",
        "\"showMessageBoxSync\"",
        "\"showOpenDialog\"",
        "\"showSaveDialog\"",
        "web-contents-created",
        "translateDataUrl",
        "translateStatusCode",
    ] {
        assert!(
            runtime.main_shell_js.contains(needle),
            "main-shell.js 缺少钩子：{needle}"
        );
    }
    for needle in [
        "Menu.buildFromTemplate",
        "Menu.setApplicationMenu",
        "proto.setToolTip",
        "proto.setContextMenu",
        "applyApplicationMenu",
    ] {
        assert!(
            runtime.main_menu_js.contains(needle),
            "main-menu.js 缺少钩子：{needle}"
        );
    }
    for script in [
        runtime.main_shell_js,
        runtime.main_menu_js,
        runtime.renderer_dom_js,
        runtime.renderer_flags_js,
    ] {
        check_js_balance(script).expect("运行时脚本结构应合法");
    }
    assert!(runtime.main_menu_js.contains("__agcnLabel"));
    assert!(runtime.main_menu_js.contains("wrapClick"));
    // 仅 sublabel 可译时也必须置 changed，否则 buildFromTemplate/setApplicationMenu 会回退到未翻译模板
    assert!(runtime.main_menu_js.contains("translatedSublabel"));
}

#[test]
fn renderer_dom_skip_and_attribute_contract() {
    let runtime = embedded_runtime();
    let dom = runtime.renderer_dom_js;
    assert!(dom.contains("data-agy-i18n-skip"));
    assert!(dom.contains("placeholder"));
    assert!(dom.contains("title"));
    assert!(dom.contains("aria-label"));
    assert!(dom.contains("alt"));
    assert!(dom.contains("MutationObserver"));
    // 跳过标签集合覆盖代码块与可编辑区域
    for tag in ["SCRIPT", "STYLE", "PRE", "TEXTAREA", "CODE"] {
        assert!(dom.contains(tag), "renderer-dom.js 缺少跳过标签：{tag}");
    }
}

#[test]
fn renderer_flags_only_patches_loopback_and_enables_i18n_experiment() {
    let runtime = embedded_runtime();
    let flags = runtime.renderer_flags_js;
    assert!(flags.contains("enable-i18n"));
    assert!(flags.contains("experimentConfig"));
    assert!(flags.contains("isLoopbackUrl"));
    assert!(flags.contains("127.0.0.1"));
    assert!(flags.contains("localhost"));
    assert!(flags.contains("PatchedWebSocket"));
    assert!(flags.contains("__agyI18nExperimentHook"));
}

#[test]
fn main_dictionary_covers_menu_dialog_and_auxiliary_page_strings() {
    let main = entries(EMBEDDED_MAIN, "main.json");
    for (en, zh) in [
        ("New Window", "新建窗口"),
        ("Quit Antigravity", "退出 Antigravity"),
        ("Undo", "撤销"),
        ("Confirm Quit", "确认退出"),
        ("Are you sure you want to quit?", "确定要退出吗？"),
        (
            "There may be agents or background tasks running.",
            "可能有智能体或后台任务正在运行。",
        ),
        ("Check for Updates", "检查更新"),
        ("No updates available", "没有可用的更新"),
        ("WSL distro not found", "未找到 WSL 发行版"),
        ("Binary not found", "未找到二进制文件"),
        ("WSL setup failed", "WSL 设置失败"),
        ("Startup failed", "启动失败"),
        ("Open workspace", "打开工作区"),
        ("Select Download Folder", "选择下载文件夹"),
        ("Welcome to Antigravity", "欢迎使用 Antigravity"),
        ("Disconnected from {host}", "已断开与 {host} 的连接"),
        ("Stop Server", "停止服务器"),
        ("Reconnect", "重新连接"),
        ("Minimize", "最小化"),
        ("Maximize", "最大化"),
        ("Close", "关闭"),
        ("Connect to WSL", "连接到 WSL"),
        ("Reopen Locally", "在本地重新打开"),
        ("Review in Hub", "在 Hub 中查看"),
        ("Stop all desktop agents", "停止所有桌面端智能体"),
        ("No agents running", "没有正在运行的智能体"),
        ("Quit", "退出"),
        ("Deny && Stop", "拒绝并停止"),
        ("Cancel", "取消"),
        ("OK", "确定"),
    ] {
        assert_pair(&main, en, zh);
    }
}

#[test]
fn renderer_dictionary_covers_dom_sample_strings() {
    let renderer = entries(EMBEDDED_RENDERER_EXTRA, "renderer-extra.json");
    assert_pair(&renderer, "System Settings", "系统设置");
    let hit = renderer
        .iter()
        .find(|entry| entry.get("en").and_then(Value::as_str) == Some("System Settings"));
    assert!(hit.is_some());
}
