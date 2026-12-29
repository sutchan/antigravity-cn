// src/fixtures.rs v2.0.0
// 合成 app.asar 夹具（测试与构建门禁用）：含主进程锚点与字面量本地化目标文件，不来自官方应用源码。

use crate::asar_pack::create_asar_buffer;
use std::collections::BTreeMap;

pub const ANCHOR_SETUP: &str = "setupApplicationMenu)(url);";
pub const ANCHOR_EARLY: &str = "const electron_1 = require(\"electron\");";

pub fn main_template() -> String {
    [
        "\"use strict\";",
        "const electron_1 = require(\"electron\");",
        "function setupApplicationMenu(url) {",
        "    (0, menu_1.setupApplicationMenu)(url);",
        "}",
        "",
    ]
    .join("\n")
}

pub fn computer_tray_fixture() -> String {
    [
        "\"use strict\";",
        "const electron_1 = require(\"electron\");",
        "function notify(row) {",
        "  return new electron_1.Notification({",
        "    title: row.status === 'needs_confirmation' ? 'An agent needs your confirmation' : 'An agent needs your permission',",
        "    body: row.label,",
        "  });",
        "}",
        "module.exports = { notify };",
        "",
    ]
    .join("\n")
}

pub fn desktop_tray_fixture() -> String {
    [
        "\"use strict\";",
        "const STATUS_TEXT = {",
        "  needs_confirmation: 'Needs confirmation',",
        "  needs_permission: 'Needs permission',",
        "  in_control: \"You're in control\",",
        "  working: 'Working',",
        "};",
        "function rowHeader(r) { return `${r.label} · ${STATUS_TEXT[r.status]}`; }",
        "module.exports = { STATUS_TEXT, rowHeader };",
        "",
    ]
    .join("\n")
}

pub fn make_asar(version: &str, main_text: &str, extra: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let package = serde_json::json!({ "name": "antigravity", "version": version });
    files.insert(
        "package.json".to_string(),
        serde_json::to_vec(&package).expect("package.json 序列化恒成功"),
    );
    files.insert(
        "dist/preload.js".to_string(),
        b"const { webFrame } = require(\"electron\");\n".to_vec(),
    );
    files.insert("dist/main.js".to_string(), main_text.as_bytes().to_vec());
    files.insert(
        "dist/computer/computerTray.js".to_string(),
        computer_tray_fixture().into_bytes(),
    );
    files.insert(
        "dist/computer/desktopTrayController.js".to_string(),
        desktop_tray_fixture().into_bytes(),
    );
    for (path, data) in extra {
        files.insert((*path).to_string(), data.clone());
    }
    create_asar_buffer(&files).expect("合成夹具 asar 构建恒成功")
}

pub fn make_default_asar(version: &str) -> Vec<u8> {
    make_asar(version, &main_template(), &[])
}
