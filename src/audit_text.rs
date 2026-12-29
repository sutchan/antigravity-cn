// src/audit_text.rs v2.0.1
// 边界静态审计文本渲染：将审计报告 Value 转为可读文本。

use serde_json::Value;

pub fn render_audit_text(report: &Value) -> String {
    let passed = report
        .pointer("/summary/passed")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut lines = vec![format!(
        "M4 边界静态审计（static-only）：{}",
        if passed { "通过" } else { "未通过" }
    )];
    if let Some(categories) = report.get("categories").and_then(Value::as_array) {
        for item in categories {
            let status = if item.get("status").and_then(Value::as_str) == Some("static-covered") {
                "OK"
            } else {
                "GAP"
            };
            lines.push(format!(
                "  [{status}] {}（{}）：{} 条（{} 条待人工终审）",
                item.get("label").and_then(Value::as_str).unwrap_or(""),
                item.get("taskRefs").and_then(Value::as_str).unwrap_or(""),
                item.get("total").and_then(Value::as_u64).unwrap_or(0),
                item.get("unreviewed").and_then(Value::as_u64).unwrap_or(0),
            ));
        }
    }
    lines.push(format!(
        "  注入符号：{}/{} 存在",
        report
            .pointer("/summary/hooksOk")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        report
            .pointer("/summary/hooksTotal")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    ));
    lines.push(format!(
        "  说明：{}",
        report.get("note").and_then(Value::as_str).unwrap_or("")
    ));
    format!("{}\n", lines.join("\n"))
}
