// tests/common/mod.rs v2.0.0
// 测试公共夹具：.tmp 沙箱目录、空进程检测、合成基线与 asar 安装目录构造。
// 每个测试 crate 只用到其中一部分函数，统一允许未使用项避免重复告警。
#![allow(dead_code)]

use antigravity_cn::errors::PatchError;
use antigravity_cn::fixtures::{make_default_asar, ANCHOR_EARLY, ANCHOR_SETUP};
use antigravity_cn::hash::sha256_buffer;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub struct Sandbox {
    pub dir: PathBuf,
}

impl Sandbox {
    pub fn new(prefix: &str) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(".tmp");
        fs::create_dir_all(&root).expect("创建 .tmp 失败");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = root.join(format!("{prefix}-{}-{nanos}-{seq}", std::process::id()));
        fs::create_dir_all(&dir).expect("创建沙箱失败");
        Sandbox { dir }
    }

    pub fn path(&self, rel: &str) -> PathBuf {
        self.dir.join(rel)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub fn no_running() -> Result<Vec<String>, PatchError> {
    Ok(Vec::new())
}

pub fn write_asar(sandbox: &Sandbox, bytes: &[u8]) -> PathBuf {
    let asar_path = sandbox.path("install/resources/app.asar");
    if let Some(parent) = asar_path.parent() {
        fs::create_dir_all(parent).expect("创建安装目录失败");
    }
    fs::write(&asar_path, bytes).expect("写入 app.asar 失败");
    asar_path
}

pub fn minimal_baseline(original: &[u8], baseline_id: &str) -> Value {
    json!({
        "schema": 1,
        "baselineId": baseline_id,
        "appVersion": "2.43.1",
        "supportedVersionPattern": "^2\\.43\\.1$",
        "asar": { "sha256": sha256_buffer(original) },
        "anchors": { "mainJsSetupCall": "setupApplicationMenu(" },
    })
}

pub fn full_baseline(original: &[u8], baseline_id: &str) -> Value {
    json!({
        "schema": 1,
        "baselineId": baseline_id,
        "appVersion": "2.43.1",
        "supportedVersionPattern": "^2\\.43\\.1$",
        "asar": { "sha256": sha256_buffer(original), "size": original.len() },
        "anchors": {
            "mainJsSetupCall": ANCHOR_SETUP,
            "mainJsEarlyHook": ANCHOR_EARLY,
        },
    })
}

pub fn write_baseline(sandbox: &Sandbox, name: &str, value: &Value) -> PathBuf {
    let path = sandbox.path(name);
    fs::write(
        &path,
        serde_json::to_string_pretty(value).expect("基线序列化失败"),
    )
    .expect("写入基线失败");
    path
}

pub fn default_original() -> Vec<u8> {
    make_default_asar("2.43.1")
}
