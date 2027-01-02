// src/cli_tools_basic.rs v2.0.5
// 基础工具命令：validate（词库校验）与 check-version（版本一致性）。

use crate::check_version::check_version;
use crate::cli_args::CliOptions;
use crate::locale_validate::validate_locale_dir;
use serde_json::{json, Value};
use std::path::Path;

pub(crate) fn run_validate(
    root: &Path,
    options: &CliOptions,
) -> Result<i32, crate::errors::PatchError> {
    let result = validate_locale_dir(&root.join("locales").join("zh-CN"));
    let passed = result.errors.is_empty();
    if options.json {
        let value = json!({
            "ok": passed,
            "errors": &result.errors,
            "summary": &result.summary,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
        );
        return Ok(if passed { 0 } else { 1 });
    }
    if !passed {
        eprintln!("本地化词库校验失败（{} 个问题）：", result.errors.len());
        for error in &result.errors {
            eprintln!("  - {error}");
        }
        return Ok(1);
    }
    let s = &result.summary;
    println!("本地化词库校验通过。");
    println!(
        "  renderer-extra: {} 条（含扫描外补充 {} 条）",
        s.renderer_entries, s.extra_renderer_entries
    );
    println!("  main: {} 条", s.main_entries);
    println!("  glossary: {} 个术语，{} 条约定", s.terms, s.conventions);
    println!(
        "  whitelist: officialCovered {}、keepEnglish {}、excluded {}，候选总数 {}",
        s.official_covered, s.keep_english, s.excluded, s.candidate_total
    );
    Ok(0)
}

pub(crate) fn run_check_version(
    root: &Path,
    options: &CliOptions,
) -> Result<i32, crate::errors::PatchError> {
    let outcome = check_version(root);
    if options.json {
        let value = match &outcome {
            Ok(version) => json!({
                "ok": true,
                "version": version,
                "failures": Vec::<String>::new(),
            }),
            Err(failures) => json!({
                "ok": false,
                "version": Value::Null,
                "failures": failures,
            }),
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
        );
        return Ok(if outcome.is_ok() { 0 } else { 1 });
    }
    match outcome {
        Ok(version) => {
            println!("版本一致性检查通过：v{version}");
            Ok(0)
        }
        Err(failures) => {
            for message in failures {
                eprintln!("版本一致性失败：{message}");
            }
            Ok(1)
        }
    }
}
