// src/cli_core.rs v2.0.1
// 补丁命令执行：install / uninstall / status / diagnose 的依赖装配与结果输出。

use crate::baseline::BaselineSpec;
use crate::cli_args::CliOptions;
use crate::errors::{usage_error, ExitCode, PatchError};
use crate::inspect::{diagnose_json, run_diagnose, run_status};
use crate::install::{run_install, InstallDeps};
use crate::logger::Logger;
use crate::paths::{
    get_data_paths, get_default_data_dir, get_default_install_dir, get_install_paths,
    resolve_user_path,
};
use crate::process_check::{list_running_app_processes, ProcessLister};
use crate::uninstall::{run_uninstall, UninstallDeps};
use crate::TOOL_VERSION;
use serde_json::Value;
use std::path::Path;

pub(crate) fn run_core_command(
    command: &str,
    options: &CliOptions,
) -> Result<(Value, String), PatchError> {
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
        other => Err(usage_error(format!("未知命令：{other}"))),
    }
}
