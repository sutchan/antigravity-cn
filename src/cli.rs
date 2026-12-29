// src/cli.rs v2.0.0
// agcn 单一命令行入口：补丁命令 install/uninstall/status/diagnose 与仓库工具命令
// validate/check-version/audit-boundaries/review-lexicon/build-patch。

use crate::audit::{audit_boundaries, render_audit_text};
use crate::baseline::BaselineSpec;
use crate::build_patch::run_build_patch;
use crate::check_version::check_version;
use crate::errors::{usage_error, ExitCode, PatchError};
use crate::inspect::{diagnose_json, run_diagnose, run_status};
use crate::install::{run_install, InstallDeps};
use crate::locale_validate::validate_locale_dir;
use crate::logger::Logger;
use crate::paths::{
    get_data_paths, get_default_data_dir, get_default_install_dir, get_install_paths,
    resolve_user_path,
};
use crate::process_check::{list_running_app_processes, ProcessLister};
use crate::review_lexicon::{
    build_review_data, render_review_markdown, review_json, ReviewOptions,
};
use crate::uninstall::{run_uninstall, UninstallDeps};
use crate::TOOL_VERSION;
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub fn help_text() -> String {
    format!(
        "agcn v{TOOL_VERSION} — Antigravity 简体中文补丁工具（非官方，Rust 实现）

用法：agcn <command> [options]

补丁命令：
  install            检测、备份并安装补丁（已打补丁则零写入；更新后自动重打）
  uninstall          校验备份并还原；若应用已更新则仅清理过期清单与备份
  status             只读查询当前安装状态与哈希
  diagnose           只读输出环境、路径、基线、锚点与进程信息

工具命令：
  validate           校验补充词库、术语表与白名单（默认读取 --root 下 locales/zh-CN）
  check-version      核对 VERSION 与文档/CI 版本口径一致性
  audit-boundaries   静态审计系统 UI 词库覆盖与注入符号（--json / --out）
  review-lexicon     生成词库人工终审对照表（--kind/--module/--status/--sample/--seed/--format/--out）
  build-patch        合成夹具验证 minimal/full 构建与生命周期，输出 dist 报告与源码 zip

选项：
  --install-dir <path>  覆盖 Antigravity 安装目录（默认 {}）
  --data-dir <path>     覆盖补丁工具数据目录（默认 {}）
  --baseline <path>     覆盖应用适配基线文件（默认使用编译期内嵌基线）
  --mode <minimal|full> 安装模式（默认 minimal；full 含主进程壳层中文汉化）
  --root <path>         工具命令的仓库根目录（默认当前目录）
  --json                以 JSON 输出命令结果（错误时向 stderr 输出 JSON）
  -h, --help            显示帮助
  -v, --version         显示版本

退出码：0 成功；1 用法错误；2 内部错误；10 不兼容；11 应用运行中；
        12 校验失败；13 IO 失败；14 未安装。
",
        get_default_install_dir().display(),
        get_default_data_dir().display()
    )
}

#[derive(Debug, Clone)]
pub struct CliOptions {
    pub json: bool,
    pub help: bool,
    pub version: bool,
    pub install_dir: Option<String>,
    pub data_dir: Option<String>,
    pub baseline: Option<String>,
    pub mode: String,
    pub root: Option<String>,
    pub out: Option<String>,
    pub kind: String,
    pub module: Option<String>,
    pub status: Option<String>,
    pub sample: usize,
    pub seed: u32,
    pub format: String,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            json: false,
            help: false,
            version: false,
            install_dir: None,
            data_dir: None,
            baseline: None,
            mode: "minimal".to_string(),
            root: None,
            out: None,
            kind: "all".to_string(),
            module: None,
            status: None,
            sample: 15,
            seed: 2026_1226,
            format: "markdown".to_string(),
        }
    }
}

pub fn parse_args(argv: &[String]) -> Result<(Option<String>, CliOptions), PatchError> {
    let mut options = CliOptions::default();
    let mut command: Option<String> = None;
    let mut i = 0;
    while i < argv.len() {
        let arg = argv[i].as_str();
        match arg {
            "--json" => options.json = true,
            "-h" | "--help" => options.help = true,
            "-v" | "--version" => options.version = true,
            "--all" => options.sample = 0,
            "--install-dir" | "--data-dir" | "--baseline" | "--mode" | "--root" | "--out"
            | "--kind" | "--module" | "--status" | "--sample" | "--seed" | "--format" => {
                let Some(value) = argv.get(i + 1) else {
                    return Err(usage_error(format!("选项 {arg} 缺少参数值")));
                };
                if value.is_empty() || value.starts_with("--") {
                    return Err(usage_error(format!("选项 {arg} 缺少参数值")));
                }
                match arg {
                    "--install-dir" => options.install_dir = Some(value.clone()),
                    "--data-dir" => options.data_dir = Some(value.clone()),
                    "--baseline" => options.baseline = Some(value.clone()),
                    "--mode" => options.mode = value.clone(),
                    "--root" => options.root = Some(value.clone()),
                    "--out" => options.out = Some(value.clone()),
                    "--kind" => options.kind = value.clone(),
                    "--module" => options.module = Some(value.clone()),
                    "--status" => options.status = Some(value.clone()),
                    "--format" => options.format = value.clone(),
                    "--sample" => {
                        options.sample = value
                            .parse::<usize>()
                            .map_err(|_| usage_error("--sample 必须为 >= 0 的整数"))?;
                    }
                    "--seed" => {
                        options.seed = value
                            .parse::<u32>()
                            .map_err(|_| usage_error("--seed 必须为整数"))?;
                    }
                    _ => unreachable!(),
                }
                i += 1;
            }
            _ if arg.starts_with('-') => {
                return Err(usage_error(format!("未知参数：{arg}")));
            }
            _ => {
                if command.is_none() {
                    command = Some(arg.to_string());
                } else {
                    return Err(usage_error(format!("未知参数：{arg}")));
                }
            }
        }
        i += 1;
    }
    Ok((command, options))
}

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

fn print_result(value: &Value, json_output: bool, text: &str) {
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(value).unwrap_or_else(|_| "null".to_string())
        );
    } else {
        println!("{text}");
    }
}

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

fn run_core_command(command: &str, options: &CliOptions) -> Result<(Value, String), PatchError> {
    if options.mode != "minimal" && options.mode != "full" {
        return Err(usage_error("--mode 仅支持 minimal 或 full"));
    }
    let install_dir =
        resolve_user_path(options.install_dir.as_deref(), &get_default_install_dir())?;
    let data_dir = resolve_user_path(options.data_dir.as_deref(), &get_default_data_dir())?;
    let install_paths = get_install_paths(&install_dir);
    let data_paths = get_data_paths(&data_dir);
    let baseline_spec = match options.baseline.as_deref() {
        Some(path) => BaselineSpec::File(resolve_user_path(Some(path), Path::new("."))?),
        None => BaselineSpec::Embedded,
    };
    let default_lister: fn() -> Result<Vec<String>, PatchError> = list_running_app_processes;
    let lister: &ProcessLister = &default_lister;

    match command {
        "install" => {
            let baseline = baseline_spec.load()?;
            let logger = Logger::new(data_paths.log_file.clone());
            let result = run_install(
                &install_paths,
                &data_paths,
                &baseline,
                &options.mode,
                TOOL_VERSION,
                &logger,
                &InstallDeps::default(),
            )?;
            let text = format!(
                "结果：{}｜版本：{}",
                result.status,
                result.app_version.as_deref().unwrap_or("未知")
            );
            let value = serde_json::to_value(&result).map_err(|err| {
                PatchError::new(ExitCode::Internal, format!("结果序列化失败：{err}"))
            })?;
            Ok((value, text))
        }
        "uninstall" => {
            let logger = Logger::new(data_paths.log_file.clone());
            let result = run_uninstall(
                &install_paths,
                &data_paths,
                &logger,
                &UninstallDeps::default(),
            )?;
            let text = format!(
                "结果：{}｜版本：{}",
                result.status,
                result.app_version.as_deref().unwrap_or("未知")
            );
            let value = serde_json::to_value(&result).map_err(|err| {
                PatchError::new(ExitCode::Internal, format!("结果序列化失败：{err}"))
            })?;
            Ok((value, text))
        }
        "status" => {
            let result = run_status(&install_paths, &data_paths);
            let text = format!(
                "状态：{}｜版本：{}｜备份完好：{}",
                result.status,
                result.app_version.as_deref().unwrap_or("未知"),
                if result.backup_intact { "是" } else { "否" }
            );
            let value = serde_json::to_value(&result).map_err(|err| {
                PatchError::new(ExitCode::Internal, format!("结果序列化失败：{err}"))
            })?;
            Ok((value, text))
        }
        "diagnose" => {
            let result = run_diagnose(
                &install_paths,
                &data_paths,
                &baseline_spec,
                TOOL_VERSION,
                lister,
            )?;
            let text = format!(
                "诊断：基线={}｜版本={}｜锚点={}｜运行中进程={}",
                if result.baseline_exists {
                    "存在"
                } else {
                    "缺失"
                },
                result.detected_version.as_deref().unwrap_or("未知"),
                if result.anchors_ok {
                    "正常"
                } else {
                    "异常"
                },
                result.running_processes.len()
            );
            Ok((diagnose_json(&result)?, text))
        }
        _ => unreachable!(),
    }
}

fn tool_error(message: impl Into<String>) -> PatchError {
    PatchError::new(ExitCode::Usage, message)
}

fn run_tool_command(command: &str, options: &CliOptions) -> Result<i32, PatchError> {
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

fn run_inner(argv: &[String]) -> Result<i32, PatchError> {
    let (command, options) = parse_args(argv)?;
    if options.version {
        println!("{TOOL_VERSION}");
        return Ok(0);
    }
    let Some(command) = command else {
        print!("{}", help_text());
        return Ok(0);
    };
    if options.help || command == "help" {
        print!("{}", help_text());
        return Ok(0);
    }
    match command.as_str() {
        "install" | "uninstall" | "status" | "diagnose" => {
            let (value, text) = run_core_command(&command, &options)?;
            print_result(&value, options.json, &text);
            Ok(0)
        }
        "validate" | "check-version" | "audit-boundaries" | "review-lexicon" | "build-patch" => {
            run_tool_command(&command, &options)
        }
        _ => Err(usage_error(format!("未知命令：{command}"))),
    }
}

pub fn run(argv: &[String]) -> i32 {
    let json_output = argv.iter().any(|arg| arg == "--json");
    match run_inner(argv) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("{}", format_cli_error(&err, json_output));
            err.exit_code.as_i32()
        }
    }
}
