// src/process_check.rs v2.0.0
// 检测 Antigravity 相关进程：运行中必须中止写入，不强杀用户进程；Windows 使用绝对路径 tasklist.exe。

use crate::errors::{io_failed, ExitCode, PatchError};
use serde_json::json;
use std::path::PathBuf;

pub type ProcessLister = dyn Fn() -> Result<Vec<String>, PatchError>;

const TARGET_PROCESS_NAMES: [&str; 2] = ["antigravity.exe", "language_server.exe"];

pub fn parse_tasklist_output(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in text.lines() {
        let Some(rest) = line.trim_start().strip_prefix('"') else {
            continue;
        };
        let Some(end) = rest.find('"') else {
            continue;
        };
        let name = rest[..end].trim();
        let lower = name.to_ascii_lowercase();
        if TARGET_PROCESS_NAMES.contains(&lower.as_str()) && !found.iter().any(|n| n == name) {
            found.push(name.to_string());
        }
    }
    found
}

pub fn list_running_app_processes() -> Result<Vec<String>, PatchError> {
    #[cfg(windows)]
    {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        let exe = PathBuf::from(root).join("System32").join("tasklist.exe");
        let output = std::process::Command::new(&exe)
            .args(["/NH", "/FO", "CSV"])
            .output()
            .map_err(|err| io_failed(format!("无法执行 tasklist 检测运行中进程：{err}")))?;
        if !output.status.success() {
            return Err(io_failed(format!(
                "tasklist 检测运行中进程失败（退出状态 {}）",
                output.status
            )));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        Ok(parse_tasklist_output(&text))
    }
    #[cfg(not(windows))]
    {
        Ok(Vec::new())
    }
}

pub fn assert_app_not_running(lister: &ProcessLister) -> Result<(), PatchError> {
    let running = lister()?;
    if running.is_empty() {
        return Ok(());
    }
    Err(PatchError::new(
        ExitCode::AppRunning,
        format!(
            "检测到 Antigravity 相关进程正在运行：{}。请完全退出应用后重试。",
            running.join("、")
        ),
    )
    .with_details(json!({ "running": running })))
}
