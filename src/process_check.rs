// src/process_check.rs v2.0.5
// 检测 Antigravity 相关进程：运行中必须中止写入，不强杀用户进程；Windows 使用绝对路径 tasklist.exe。
// tasklist 卡住时按超时中止（宁可拒绝写入，也不在应用可能运行时动 asar）。

use crate::errors::{io_failed, ExitCode, PatchError};
use serde_json::json;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub type ProcessLister = dyn Fn() -> Result<Vec<String>, PatchError>;

const TARGET_PROCESS_NAMES: [&str; 2] = ["antigravity.exe", "language_server.exe"];
const TASKLIST_TIMEOUT_MS: u64 = 15_000;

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

fn timeout_error() -> PatchError {
    PatchError::new(
        ExitCode::IoFailed,
        format!(
            "进程检测超时：tasklist.exe 在 {} 秒内未返回。为避免在应用可能仍在运行时写入补丁，已中止本次操作。请稍后重试；若持续出现，请手动确认 Antigravity 已完全退出后再执行。",
            TASKLIST_TIMEOUT_MS / 1000
        ),
    )
    .with_details(json!({ "reason": "tasklist-timeout", "timeoutMs": TASKLIST_TIMEOUT_MS }))
}

// 输出走独立线程读取，避免管道写满导致子进程阻塞；主线程按超时轮询退出状态
fn run_tasklist(exe: &Path, filter: Option<&str>) -> Result<String, PatchError> {
    let mut command = Command::new(exe);
    if let Some(imagename) = filter {
        command.args(["/FI", &format!("IMAGENAME eq {imagename}")]);
    }
    let mut child = command
        .args(["/NH", "/FO", "CSV"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| io_failed(format!("无法执行 tasklist 检测运行中进程：{err}")))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| io_failed("无法读取 tasklist 输出管道"))?;
    let reader = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = stdout.read_to_end(&mut buffer);
        buffer
    });
    let timeout = Duration::from_millis(TASKLIST_TIMEOUT_MS);
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let buffer = reader.join().unwrap_or_default();
                if !status.success() {
                    return Err(io_failed(format!(
                        "tasklist 检测运行中进程失败（退出状态 {status}）"
                    )));
                }
                return Ok(String::from_utf8_lossy(&buffer).into_owned());
            }
            Ok(None) => {
                if started.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return Err(timeout_error());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(err) => {
                let _ = child.kill();
                let _ = reader.join();
                return Err(io_failed(format!("tasklist 检测运行中进程失败：{err}")));
            }
        }
    }
}

pub fn list_running_app_processes() -> Result<Vec<String>, PatchError> {
    #[cfg(windows)]
    {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string());
        let exe = PathBuf::from(root).join("System32").join("tasklist.exe");
        // 按镜像名过滤逐个查询：全量枚举在本机出现过卡死，且进程表越大越易触发
        let mut found: Vec<String> = Vec::new();
        for target in TARGET_PROCESS_NAMES {
            let text = run_tasklist(&exe, Some(target))?;
            for name in parse_tasklist_output(&text) {
                if !found.iter().any(|n| n.eq_ignore_ascii_case(&name)) {
                    found.push(name);
                }
            }
        }
        Ok(found)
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
