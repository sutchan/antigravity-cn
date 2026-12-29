// src/build_patch.rs v2.0.0
// 补丁构建门禁与源码分发打包：合成夹具验证 minimal/full 构建与生命周期，输出构建报告与源码 zip。

use crate::asar::{list_files, parse_asar, read_entry};
use crate::baseline::{load_baseline_file, load_baseline_str, Baseline};
use crate::errors::{internal_error, PatchError};
use crate::fixtures::{make_default_asar, ANCHOR_EARLY, ANCHOR_SETUP};
use crate::hash::{sha256_buffer, sha256_file};
use crate::inject_build::build_patched_asar;
use crate::inspect::{run_diagnose, run_status};
use crate::install::{run_install, InstallDeps};
use crate::js_sanity::check_js_balance;
use crate::paths::{get_data_paths, get_install_paths};
use crate::process_check::ProcessLister;
use crate::time::iso8601_now;
use crate::uninstall::{run_uninstall, UninstallDeps};
use crate::zip::{create_zip, ZipEntry};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

const SOURCE_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "README.md",
    "LICENSE",
    "CHANGELOG.md",
    "VERSION",
    "PROMPT.md",
    "vercel.json",
];
const SOURCE_DIRS: &[&str] = &[
    "src",
    "runtime",
    "locales",
    "manifests",
    "tests",
    "docs",
    ".github",
    "landing",
];

fn walk(dir: &Path, prefix: &str, out: &mut Vec<String>) {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == ".tmp" || name == "node_modules" || name == "target" {
            continue;
        }
        let rel = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        let path = entry.path();
        if path.is_dir() {
            walk(&path, &rel, out);
        } else if path.is_file() {
            out.push(rel);
        }
    }
}

pub fn collect_source_paths(root: &Path) -> Vec<String> {
    let mut files: Vec<String> = SOURCE_FILES.iter().map(|s| s.to_string()).collect();
    for dir in SOURCE_DIRS {
        walk(&root.join(dir), dir, &mut files);
    }
    files.retain(|rel| root.join(rel).is_file());
    files.sort();
    files
}

fn count_matches(text: &str, needle: &str) -> usize {
    if needle.is_empty() {
        0
    } else {
        text.matches(needle).count()
    }
}

struct BuiltMode {
    report: Value,
    original_bytes: usize,
}

fn assert_built_asar(
    buffer: &[u8],
    mode: &str,
    original: &[u8],
    anchors: &crate::baseline::Anchors,
) -> Result<BuiltMode, PatchError> {
    let parsed = parse_asar(buffer)?;
    let entries = list_files(&parsed.header)?;
    let paths: HashSet<String> = entries.iter().map(|(path, _)| path.clone()).collect();
    let mut js_files_checked = 0usize;
    for (path, _) in &entries {
        if !path.ends_with(".js") {
            continue;
        }
        js_files_checked += 1;
        let text = String::from_utf8_lossy(read_entry(buffer, &parsed, path)?).into_owned();
        if text.contains("/*__AGCN_") {
            return Err(internal_error(format!("{mode} 残留构建标记：{path}")));
        }
        check_js_balance(&text)
            .map_err(|err| internal_error(format!("{mode} 脚本语法错误：{path}（{err}）")))?;
    }
    let main_text =
        String::from_utf8_lossy(read_entry(buffer, &parsed, "dist/main.js")?).into_owned();
    let mut required: Vec<&str> = vec![
        "dist/preload.js",
        "dist/agy-i18n-translator.js",
        "dist/agy-i18n-core.js",
    ];
    if mode == "minimal" {
        let expected = String::from_utf8_lossy(read_entry(
            original,
            &parse_asar(original)?,
            "dist/main.js",
        )?)
        .into_owned();
        if main_text != expected {
            return Err(internal_error("minimal 不应改写 dist/main.js"));
        }
        if paths.contains("dist/agy-i18n-main.js") {
            return Err(internal_error("minimal 不应新增主进程模块"));
        }
    } else {
        required.extend([
            "dist/main.js",
            "dist/agy-i18n-main.js",
            "dist/agy-i18n-main-menu.js",
            "dist/agy-i18n-main-shell.js",
            "dist/computer/computerTray.js",
            "dist/computer/desktopTrayController.js",
        ]);
        if let Some(early) = anchors.main_js_early_hook.as_deref() {
            if count_matches(&main_text, early) != 1 {
                return Err(internal_error("早期装载锚点应唯一"));
            }
        }
        if count_matches(&main_text, &anchors.main_js_setup_call) != 1 {
            return Err(internal_error("菜单调用锚点应唯一"));
        }
        if count_matches(&main_text, "agcn: L2 主进程壳层装载") != 1 {
            return Err(internal_error("主进程壳层装载标记应唯一"));
        }
        if count_matches(&main_text, "agcn: L2 菜单本地化应用") != 1 {
            return Err(internal_error("菜单本地化应用标记应唯一"));
        }
        let tray = String::from_utf8_lossy(read_entry(
            buffer,
            &parsed,
            "dist/computer/computerTray.js",
        )?)
        .into_owned();
        if !tray.contains("智能体需要您的确认") {
            return Err(internal_error("主进程字面量未本地化：computerTray.js"));
        }
    }
    for rel in &required {
        if !paths.contains(*rel) {
            return Err(internal_error(format!("{mode} 缺少文件：{rel}")));
        }
    }
    Ok(BuiltMode {
        report: json!({
            "originalSha256": sha256_buffer(original),
            "patchedSha256": sha256_buffer(buffer),
            "patchedBytes": buffer.len(),
            "jsFilesChecked": js_files_checked,
            "requiredFiles": required,
        }),
        original_bytes: original.len(),
    })
}

fn verify_lifecycle(
    sandbox_dir: &Path,
    baseline: &Baseline,
    original: &[u8],
    tool_version: &str,
) -> Result<Value, PatchError> {
    let install_dir = sandbox_dir.join("install");
    let data_dir = sandbox_dir.join("data");
    let asar_path = install_dir.join("resources").join("app.asar");
    fs::create_dir_all(asar_path.parent().unwrap_or(sandbox_dir))
        .map_err(|err| internal_error(format!("无法创建沙箱目录：{err}")))?;
    let fixture_baseline = json!({
        "schema": 1,
        "baselineId": baseline.baseline_id,
        "appVersion": baseline.app_version,
        "supportedVersionPattern": baseline.supported_version_pattern,
        "asar": { "sha256": sha256_buffer(original), "size": original.len() },
        "anchors": {
            "mainJsSetupCall": baseline.anchors.main_js_setup_call,
            "mainJsEarlyHook": baseline.anchors.main_js_early_hook,
        },
    });
    let baseline_file: PathBuf = sandbox_dir.join("baseline.json");
    let baseline_text = serde_json::to_string_pretty(&fixture_baseline)
        .map_err(|err| internal_error(format!("基线序列化失败：{err}")))?;
    fs::write(&baseline_file, format!("{baseline_text}\n"))
        .map_err(|err| internal_error(format!("无法写入沙箱基线：{err}")))?;
    let fixture_loaded = load_baseline_file(&baseline_file)?;

    let lister: fn() -> Result<Vec<String>, PatchError> = || Ok(Vec::new());
    let lister_ref: &ProcessLister = &lister;
    let install_deps = InstallDeps {
        list_processes: Some(lister_ref),
        ..Default::default()
    };
    let uninstall_deps = UninstallDeps {
        list_processes: Some(lister_ref),
    };
    let logger = crate::logger::Logger::null();

    let mut results = BTreeMap::new();
    for mode in ["minimal", "full"] {
        let _ = fs::remove_dir_all(&data_dir);
        fs::write(&asar_path, original)
            .map_err(|err| internal_error(format!("无法写入沙箱 asar：{err}")))?;
        let install_paths = get_install_paths(&install_dir);
        let data_paths = get_data_paths(&data_dir);
        let installed = run_install(
            &install_paths,
            &data_paths,
            &fixture_loaded,
            mode,
            tool_version,
            &logger,
            &install_deps,
        )?;
        if installed.status != "patched" {
            return Err(internal_error(format!(
                "{mode} 安装状态异常：{}",
                installed.status
            )));
        }
        if installed.manifest.tool_version != tool_version {
            return Err(internal_error(format!("{mode} 清单 toolVersion 不一致")));
        }
        if installed.manifest.mode != mode {
            return Err(internal_error(format!("{mode} 清单 mode 不一致")));
        }
        let patched_hash = sha256_file(&asar_path)
            .map_err(|err| internal_error(format!("无法计算补丁哈希：{err}")))?;
        if patched_hash != installed.manifest.patched_sha256 {
            return Err(internal_error(format!("{mode} 补丁哈希与清单不一致")));
        }
        let status = run_status(&install_paths, &data_paths);
        if status.status != "patched" {
            return Err(internal_error(format!(
                "{mode} status 异常：{}",
                status.status
            )));
        }
        let baseline_spec = crate::baseline::BaselineSpec::File(baseline_file.clone());
        let diagnose = run_diagnose(
            &install_paths,
            &data_paths,
            &baseline_spec,
            tool_version,
            lister_ref,
        )?;
        if !diagnose.anchors_ok {
            return Err(internal_error(format!("{mode} diagnose 锚点检查失败")));
        }
        let again = run_install(
            &install_paths,
            &data_paths,
            &fixture_loaded,
            mode,
            tool_version,
            &logger,
            &install_deps,
        )?;
        if again.status != "already-patched" {
            return Err(internal_error(format!(
                "{mode} 重复安装状态异常：{}",
                again.status
            )));
        }
        if sha256_file(&asar_path).map_err(|err| internal_error(format!("{err}")))? != patched_hash
        {
            return Err(internal_error(format!("{mode} 重复安装不应写入")));
        }
        let removed = run_uninstall(&install_paths, &data_paths, &logger, &uninstall_deps)?;
        if removed.status != "restored" {
            return Err(internal_error(format!(
                "{mode} 卸载状态异常：{}",
                removed.status
            )));
        }
        let restored_hash = sha256_file(&asar_path)
            .map_err(|err| internal_error(format!("无法计算还原哈希：{err}")))?;
        if restored_hash != sha256_buffer(original) {
            return Err(internal_error(format!("{mode} 卸载还原哈希不一致")));
        }
        results.insert(
            mode.to_string(),
            json!({
                "status": installed.status,
                "modifiedFiles": installed.manifest.modified_files.len(),
                "patchedSha256": patched_hash,
                "restoredSha256": restored_hash,
                "steps": ["install", "status", "diagnose", "already-patched", "uninstall"],
            }),
        );
    }
    Ok(Value::Object(results.into_iter().collect()))
}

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
