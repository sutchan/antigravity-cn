// src/inject_main.rs v2.0.1
// full 模式主进程壳层注入：构建壳层脚本并在 dist/main.js 的两处唯一锚点追加装载调用。

use crate::baseline::Anchors;
use crate::errors::{incompatible, PatchError};
use crate::inject_build::{build_main_pairs, json_string};
use crate::locale::RuntimeAssets;

pub fn build_main_shell_script(runtime: &RuntimeAssets) -> Result<String, PatchError> {
    let main_pairs = json_string(&build_main_pairs()?)?;
    replace_once_anchor(
        runtime.main_js,
        "/*__AGCN_MAIN_PAIRS__*/[]",
        &main_pairs,
        "main 壳层主进程词条",
    )
}

fn replace_once_anchor(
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
