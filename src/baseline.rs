// src/baseline.rs v2.0.0
// 应用版本适配基线（manifests/*.json）：版本范围、基线哈希与注入锚点解析校验。

use crate::errors::{incompatible, PatchError};
use crate::locale::EMBEDDED_BASELINE;
use regex::Regex;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Anchors {
    pub main_js_setup_call: String,
    pub main_js_early_hook: Option<String>,
    pub preload_web_frame: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Baseline {
    pub schema: u64,
    pub baseline_id: String,
    pub app_version: Option<String>,
    pub supported_version_pattern: String,
    pub asar_sha256: Option<String>,
    pub anchors: Anchors,
    version_regex: Regex,
}

fn parse_baseline(value: Value) -> Result<Baseline, PatchError> {
    let schema = value
        .get("schema")
        .and_then(Value::as_u64)
        .filter(|schema| *schema == 1)
        .ok_or_else(|| incompatible("应用适配基线 schema 不受支持"))?;
    let baseline_id = value
        .get("baselineId")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty())
        .ok_or_else(|| incompatible("应用适配基线缺少 baselineId"))?
        .to_string();
    let pattern = value
        .get("supportedVersionPattern")
        .and_then(Value::as_str)
        .ok_or_else(|| incompatible("应用适配基线缺少 supportedVersionPattern"))?
        .to_string();
    let version_regex = Regex::new(&pattern)
        .map_err(|_| incompatible("应用适配基线 supportedVersionPattern 不是合法正则"))?;
    let anchors_obj = value
        .get("anchors")
        .filter(|anchors| anchors.is_object())
        .ok_or_else(|| incompatible("应用适配基线缺少注入锚点定义"))?;
    let setup_call = anchors_obj
        .get("mainJsSetupCall")
        .and_then(Value::as_str)
        .ok_or_else(|| incompatible("应用适配基线缺少注入锚点定义"))?
        .to_string();
    let anchors = Anchors {
        main_js_setup_call: setup_call,
        main_js_early_hook: anchors_obj
            .get("mainJsEarlyHook")
            .and_then(Value::as_str)
            .map(String::from),
        preload_web_frame: anchors_obj
            .get("preloadWebFrame")
            .and_then(Value::as_str)
            .map(String::from),
    };
    Ok(Baseline {
        schema,
        baseline_id,
        app_version: value
            .get("appVersion")
            .and_then(Value::as_str)
            .map(String::from),
        supported_version_pattern: pattern,
        asar_sha256: value
            .pointer("/asar/sha256")
            .and_then(Value::as_str)
            .map(String::from),
        anchors,
        version_regex,
    })
}

pub fn load_baseline_str(text: &str) -> Result<Baseline, PatchError> {
    let value: Value =
        serde_json::from_str(text).map_err(|_| incompatible("无法读取应用适配基线文件"))?;
    parse_baseline(value)
}

pub fn load_baseline_file(path: &Path) -> Result<Baseline, PatchError> {
    let text = fs::read_to_string(path).map_err(|_| incompatible("无法读取应用适配基线文件"))?;
    load_baseline_str(&text)
}

/// 基线来源：默认使用编译期内嵌基线，`--baseline <path>` 时读取外部文件。
#[derive(Debug, Clone)]
pub enum BaselineSpec {
    Embedded,
    File(PathBuf),
}

impl BaselineSpec {
    pub fn label(&self) -> String {
        match self {
            BaselineSpec::Embedded => "<embedded>".to_string(),
            BaselineSpec::File(path) => path.to_string_lossy().into_owned(),
        }
    }

    pub fn exists(&self) -> bool {
        match self {
            BaselineSpec::Embedded => true,
            BaselineSpec::File(path) => path.is_file(),
        }
    }

    pub fn load(&self) -> Result<Baseline, PatchError> {
        match self {
            BaselineSpec::Embedded => load_baseline_str(EMBEDDED_BASELINE),
            BaselineSpec::File(path) => load_baseline_file(path),
        }
    }
}

pub fn is_version_supported(baseline: &Baseline, app_version: &str) -> bool {
    !app_version.is_empty() && baseline.version_regex.is_match(app_version)
}

pub fn matches_baseline_asar(baseline: &Baseline, sha256: &str) -> bool {
    baseline.asar_sha256.as_deref() == Some(sha256)
}

pub fn assert_version_supported(baseline: &Baseline, app_version: &str) -> Result<(), PatchError> {
    if is_version_supported(baseline, app_version) {
        return Ok(());
    }
    let shown = if app_version.is_empty() {
        "未知"
    } else {
        app_version
    };
    let base = baseline.app_version.as_deref().unwrap_or("未知");
    Err(incompatible(format!(
        "当前 Antigravity 版本 {shown} 不在支持范围（基线 {base}，支持 {}），未做任何写入。",
        baseline.supported_version_pattern
    )))
}
