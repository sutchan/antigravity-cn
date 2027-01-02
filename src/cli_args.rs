// src/cli_args.rs v2.0.3
// CLI 参数定义与解析：帮助文本、选项结构体与参数校验（拒绝未知参数与缺失值）。

use crate::errors::{usage_error, PatchError};
use crate::paths::{get_default_data_dir, get_default_install_dir};
use crate::TOOL_VERSION;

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
  check-official     官方 en.json / zh-CN.json 键变化检测（--official-en/--official-zh，只读）

选项：
  --install-dir <path>  覆盖 Antigravity 安装目录（默认 {}）
  --data-dir <path>     覆盖补丁工具数据目录（默认 {}）
  --baseline <path>     覆盖应用适配基线文件（默认使用编译期内嵌基线）
  --mode <minimal|full> 安装模式（默认 minimal；full 含主进程壳层中文汉化）
  --root <path>         工具命令的仓库根目录（默认当前目录）
  --official-en <path>  官方 en.json 路径（check-official 必填，只读）
  --official-zh <path>  官方 zh-CN.json 路径（check-official 必填，只读）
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
    pub official_en: Option<String>,
    pub official_zh: Option<String>,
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
            official_en: None,
            official_zh: None,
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
            | "--official-en" | "--official-zh" | "--kind" | "--module" | "--status"
            | "--sample" | "--seed" | "--format" => {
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
                    "--official-en" => options.official_en = Some(value.clone()),
                    "--official-zh" => options.official_zh = Some(value.clone()),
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
                    _ => return Err(usage_error(format!("选项 {arg} 缺少赋值分支"))),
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
