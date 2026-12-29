// src/install_validate.rs v2.0.1
// 安装前校验辅助：读取应用版本并核对主进程注入锚点（minimal/full 要求不同）。

use crate::asar::{read_asar_package_version, read_entry, ParsedAsar};
use crate::baseline::Anchors;
use crate::errors::{incompatible, PatchError};

pub const MINIMAL_FILES: [&str; 3] = [
    "dist/preload.js",
    "dist/agy-i18n-translator.js",
    "dist/agy-i18n-core.js",
];
pub const FULL_FILES: [&str; 9] = [
    "dist/preload.js",
    "dist/agy-i18n-translator.js",
    "dist/agy-i18n-core.js",
    "dist/main.js",
    "dist/agy-i18n-main.js",
    "dist/agy-i18n-main-menu.js",
    "dist/agy-i18n-main-shell.js",
    "dist/computer/computerTray.js",
    "dist/computer/desktopTrayController.js",
];

pub(crate) fn read_app_version(
    asar_buffer: &[u8],
    parsed: &ParsedAsar,
) -> Result<String, PatchError> {
    // 缺少 package.json 时按不兼容处理，不猜测版本
    read_asar_package_version(asar_buffer, parsed)
        .ok_or_else(|| incompatible("app.asar 中缺少可识别的 package.json 版本，未做任何写入"))
}

fn count_occurrences(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        0
    } else {
        text.matches(needle).count()
    }
}

pub(crate) fn assert_anchor(
    asar_buffer: &[u8],
    parsed: &ParsedAsar,
    anchors: &Anchors,
    mode: &str,
) -> Result<(), PatchError> {
    let main = read_entry(asar_buffer, parsed, "dist/main.js")?;
    let main = String::from_utf8_lossy(main);
    let setup_anchor = anchors.main_js_setup_call.as_str();
    if mode == "full" {
        if setup_anchor.is_empty() || count_occurrences(&main, setup_anchor) != 1 {
            return Err(incompatible("主进程菜单锚点缺失或重复，未做任何写入"));
        }
        let early_ok = anchors
            .main_js_early_hook
            .as_deref()
            .filter(|anchor| !anchor.is_empty())
            .map(|anchor| count_occurrences(&main, anchor) == 1)
            .unwrap_or(false);
        if !early_ok {
            return Err(incompatible("主进程壳层锚点缺失或重复，未做任何写入"));
        }
        return Ok(());
    }
    if setup_anchor.is_empty() || !main.contains(setup_anchor) {
        return Err(incompatible("主进程锚点缺失，未做任何写入"));
    }
    Ok(())
}
