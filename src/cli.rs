// src/cli.rs v2.0.3
// agcn 单一命令行入口：补丁命令 install/uninstall/status/diagnose 与仓库工具命令
// validate/check-version/audit-boundaries/review-lexicon/build-patch/check-official。

use crate::cli_args::parse_args;
use crate::cli_core::run_core_command;
use crate::cli_error::print_result;
use crate::cli_tools::run_tool_command;
use crate::errors::{usage_error, PatchError};
use crate::TOOL_VERSION;

pub use crate::cli_args::{help_text, CliOptions};
pub use crate::cli_error::{describe_error, format_cli_error};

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
        "validate" | "check-version" | "audit-boundaries" | "review-lexicon" | "build-patch"
        | "check-official" => run_tool_command(&command, &options),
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
