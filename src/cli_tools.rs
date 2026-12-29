// src/cli_tools.rs v2.0.1
// 工具命令执行：validate / check-version / audit-boundaries / review-lexicon / build-patch。

use crate::audit::{audit_boundaries, render_audit_text};
use crate::build_patch::run_build_patch;
use crate::check_version::check_version;
use crate::cli_args::CliOptions;
use crate::errors::{usage_error, ExitCode, PatchError};
use crate::locale_validate::validate_locale_dir;
use crate::paths::resolve_user_path;
use crate::review_lexicon::{
    build_review_data, render_review_markdown, review_json, ReviewOptions,
};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

fn resolve_root(options: &CliOptions) -> Result<PathBuf, PatchError> {
    let fallback = std::env::current_dir()
        .map_err(|err| PatchError::new(ExitCode::Internal, format!("无法获取当前目录：{err}")))?;
    resolve_user_path(options.root.as_deref(), &fallback)
}

fn resolve_out(out: &Option<String>) -> Result<Option<PathBuf>, PatchError> {
    let Some(raw) = out else {
        return Ok(None);
    };
    let cwd = std::env::current_dir()
        .map_err(|err| PatchError::new(ExitCode::Internal, format!("无法获取当前目录：{err}")))?;
    Ok(Some(resolve_user_path(Some(raw.as_str()), &cwd)?))
}

fn write_output_file(target: &Path, content: &str) -> Result<(), PatchError> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            PatchError::new(ExitCode::IoFailed, format!("无法创建输出目录：{err}"))
        })?;
    }
    fs::write(target, content)
        .map_err(|err| PatchError::new(ExitCode::IoFailed, format!("无法写入输出文件：{err}")))
}

fn tool_error(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::Usage, message)
}

pub(crate) fn run_tool_command(command: &str, options: &CliOptions) -> Result<i32, PatchError> {
    let root = resolve_root(options)?;
    match command {
        "validate" => {
            let result = validate_locale_dir(&root.join("locales").join("zh-CN"));
            if !result.errors.is_empty() {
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
        "check-version" => match check_version(&root) {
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
        },
        "audit-boundaries" => {
            let report = audit_boundaries(&root).map_err(tool_error)?;
            let output = if options.json {
                format!(
                    "{}\n",
                    serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".to_string())
                )
            } else {
                render_audit_text(&report)
            };
            if let Some(target) = resolve_out(&options.out)? {
                write_output_file(&target, &output)?;
                println!("已写入边界静态审计：{}", target.display());
            } else {
                print!("{output}");
            }
            let passed = report
                .pointer("/summary/passed")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            Ok(if passed { 0 } else { 1 })
        }
        "review-lexicon" => {
            if !["main", "renderer", "glossary", "all"].contains(&options.kind.as_str()) {
                return Err(tool_error("--kind 仅支持 main/renderer/glossary/all"));
            }
            if options.format != "markdown" && options.format != "json" {
                return Err(tool_error("--format 仅支持 markdown/json"));
            }
            let data = build_review_data(&root).map_err(tool_error)?;
            let review_options = ReviewOptions {
                kind: options.kind.clone(),
                module: options.module.clone(),
                status: options.status.clone(),
                sample: options.sample,
                seed: options.seed,
            };
            let output = if options.format == "json" {
                let value = review_json(
                    &data,
                    &review_options,
                    &options.format,
                    options.out.as_deref(),
                );
                format!(
                    "{}\n",
                    serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".to_string())
                )
            } else {
                render_review_markdown(&data, &review_options)
            };
            if let Some(target) = resolve_out(&options.out)? {
                write_output_file(&target, &output)?;
                println!("已生成审校对照表：{}", target.display());
            } else {
                print!("{output}");
            }
            Ok(0)
        }
        "build-patch" => match run_build_patch(&root) {
            Ok(()) => Ok(0),
            Err(err) => {
                eprintln!("补丁构建失败：{}", err.message);
                Ok(1)
            }
        },
        _ => Err(usage_error(format!("未知命令：{command}"))),
    }
}
