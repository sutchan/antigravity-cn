// src/build_patch.rs v2.0.1
// 补丁构建门禁与源码分发打包：合成夹具验证 minimal/full 构建与生命周期，输出构建报告与源码 zip。

use crate::asar::parse_asar;
use crate::baseline::{load_baseline_str, Baseline};
use crate::build_patch_assert::assert_built_asar;
use crate::build_patch_verify::verify_lifecycle;
use crate::errors::{internal_error, PatchError};
use crate::fixtures::{make_default_asar, ANCHOR_EARLY, ANCHOR_SETUP};
use crate::inject_build::build_patched_asar;
use crate::time::iso8601_now;
use crate::zip::{create_zip, ZipEntry};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub use crate::build_patch_source::collect_source_paths;

pub fn verify_patch_build(
    baseline: &Baseline,
    tool_version: &str,
    sandbox_dir: &Path,
) -> Result<Value, PatchError> {
    if baseline.anchors.main_js_setup_call != ANCHOR_SETUP {
        return Err(internal_error("合成夹具锚点与基线漂移：mainJsSetupCall"));
    }
    if baseline.anchors.main_js_early_hook.as_deref() != Some(ANCHOR_EARLY) {
        return Err(internal_error("合成夹具锚点与基线漂移：mainJsEarlyHook"));
    }
    let app_version = baseline
        .app_version
        .clone()
        .unwrap_or_else(|| "2.43.1".to_string());
    let original = make_default_asar(&app_version);
    let parsed = parse_asar(&original)?;
    let mut modes = serde_json::Map::new();
    for mode in ["minimal", "full"] {
        let patched = build_patched_asar(&original, &parsed, mode, &baseline.anchors)?;
        let built = assert_built_asar(&patched, mode, &original, &baseline.anchors)?;
        let mut report = built.report;
        if let Some(obj) = report.as_object_mut() {
            obj.insert("originalBytes".to_string(), json!(built.original_bytes));
        }
        modes.insert(mode.to_string(), report);
    }
    let lifecycle = verify_lifecycle(sandbox_dir, baseline, &original, tool_version)?;
    Ok(json!({
        "toolVersion": tool_version,
        "baselineId": baseline.baseline_id,
        "appVersion": app_version,
        "fixtureOnly": true,
        "note": "构建验证基于 src/fixtures.rs 合成夹具，不含 Antigravity 官方文件；产物不可作为真实应用补丁安装。",
        "modes": modes,
        "lifecycle": lifecycle,
    }))
}

fn unique_sandbox_dir(root: &Path) -> Result<PathBuf, PatchError> {
    let tmp = root.join(".tmp");
    fs::create_dir_all(&tmp).map_err(|err| internal_error(format!("无法创建 .tmp 目录：{err}")))?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = tmp.join(format!("build-patch-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|err| internal_error(format!("无法创建沙箱目录：{err}")))?;
    Ok(dir)
}

pub fn run_build_patch(root: &Path) -> Result<(), PatchError> {
    let version = fs::read_to_string(root.join("VERSION"))
        .map_err(|err| internal_error(format!("无法读取 VERSION：{err}")))?
        .trim()
        .to_string();
    if version != crate::TOOL_VERSION {
        return Err(internal_error(format!(
            "VERSION 版本 {version} 与二进制工具版本 {} 不一致",
            crate::TOOL_VERSION
        )));
    }
    let baseline_text = fs::read_to_string(root.join("manifests/baseline-2.43.1.json"))
        .map_err(|err| internal_error(format!("无法读取适配基线：{err}")))?;
    let baseline = load_baseline_str(&baseline_text)?;

    let sandbox_dir = unique_sandbox_dir(root)?;
    let verified = verify_patch_build(&baseline, &version, &sandbox_dir);
    let _ = fs::remove_dir_all(&sandbox_dir);
    let mut report = verified?;
    if let Some(obj) = report.as_object_mut() {
        obj.insert("generatedAt".to_string(), json!(iso8601_now()));
    }

    let dist = root.join("dist");
    fs::create_dir_all(&dist)
        .map_err(|err| internal_error(format!("无法创建 dist 目录：{err}")))?;
    let report_text = serde_json::to_string_pretty(&report)
        .map_err(|err| internal_error(format!("构建报告序列化失败：{err}")))?;
    fs::write(dist.join("build-report.json"), format!("{report_text}\n"))
        .map_err(|err| internal_error(format!("无法写入构建报告：{err}")))?;

    let source_paths = collect_source_paths(root);
    let zip_name = format!("antigravity-cn-v{version}-source.zip");
    let entries: Vec<ZipEntry> = source_paths
        .iter()
        .map(|rel| {
            let data = fs::read(root.join(rel))
                .map_err(|err| internal_error(format!("无法读取源文件 {rel}：{err}")))?;
            Ok(ZipEntry {
                name: rel.clone(),
                data,
            })
        })
        .collect::<Result<Vec<_>, PatchError>>()?;
    let zip_bytes = create_zip(&entries);
    fs::write(dist.join(&zip_name), &zip_bytes)
        .map_err(|err| internal_error(format!("无法写入源码包：{err}")))?;

    println!(
        "补丁构建验证通过：v{version}（基线 {}）",
        baseline.baseline_id
    );
    for mode in ["minimal", "full"] {
        let item = &report["modes"][mode];
        println!(
            "  {mode}: {} B → {} B｜检查 {} 个 JS｜patchedSha256={}",
            item["originalBytes"].as_u64().unwrap_or(0),
            item["patchedBytes"].as_u64().unwrap_or(0),
            item["jsFilesChecked"].as_u64().unwrap_or(0),
            item["patchedSha256"].as_str().unwrap_or("")
        );
    }
    println!("  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过");
    println!(
        "产物：dist/{zip_name}（{} 文件，{} B）",
        source_paths.len(),
        zip_bytes.len()
    );
    println!("报告：dist/build-report.json");
    Ok(())
}
