// src/errors.rs v2.0.0
// 统一退出码与可预期错误类型；CLI 据此输出脱敏信息并决定进程退出状态。

use serde_json::Value;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ExitCode {
    Ok = 0,
    Usage = 1,
    Internal = 2,
    Incompatible = 10,
    AppRunning = 11,
    VerifyFailed = 12,
    IoFailed = 13,
    NotInstalled = 14,
}

impl ExitCode {
    pub fn as_i32(self) -> i32 {
        self as i32
    }
}

#[derive(Debug, Clone)]
pub struct PatchError {
    pub exit_code: ExitCode,
    pub message: String,
    pub details: Option<Value>,
}

impl PatchError {
    pub fn new(exit_code: ExitCode, message: impl Into<String>) -> Self {
        Self {
            exit_code,
            message: message.into(),
            details: None,
        }
    }

    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }
}

impl fmt::Display for PatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PatchError {}

pub fn usage_error(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::Usage, message)
}

pub fn internal_error(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::Internal, message)
}

pub fn incompatible(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::Incompatible, message)
}

pub fn verify_failed(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::VerifyFailed, message)
}

pub fn io_failed(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::IoFailed, message)
}

pub fn not_installed(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::NotInstalled, message)
}
