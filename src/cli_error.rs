// src/cli_error.rs v2.0.1
// CLI 错误映射与结果输出：退出码/消息格式化（文本与 JSON）及 stdout 打印。

use crate::errors::{ExitCode, PatchError};
use serde_json::{json, Value};

pub fn describe_error(err: &PatchError) -> (i32, String) {
    let code = err.exit_code.as_i32();
    let message = if err.exit_code == ExitCode::Internal && !err.message.starts_with("内部错误：")
    {
        format!("内部错误：{}", err.message)
    } else {
        err.message.clone()
    };
    (code, message)
}

pub fn format_cli_error(err: &PatchError, json_output: bool) -> String {
    let (exit_code, message) = describe_error(err);
    if json_output {
        serde_json::to_string_pretty(
            &json!({ "error": { "exitCode": exit_code, "message": message } }),
        )
        .unwrap_or_default()
    } else {
        format!("错误：{message}")
    }
}

pub(crate) fn print_result(value: &Value, json_output: bool, text: &str) {
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(value).unwrap_or_else(|_| "null".to_string())
        );
    } else {
        println!("{text}");
    }
}
