// src/inject_patch.rs v2.0.1
// 打补丁 asar 构建：组合最小/完整模式的替换与新增文件集合，调用 asar 重打包。

use crate::asar::{read_entry, ParsedAsar};
use crate::asar_pack::patch_asar_buffer;
use crate::baseline::Anchors;
use crate::errors::{incompatible, PatchError};
use crate::inject_build::{
    build_core_script, build_preload_snippet, build_renderer_dict, build_renderer_script,
    build_translator_script,
};
use crate::inject_main::{build_main_shell_script, inject_main_shell};
use crate::locale::embedded_runtime;
use crate::main_literals::apply_main_literals;
use std::collections::BTreeMap;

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
