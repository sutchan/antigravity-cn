#!/usr/bin/env node
// patch/cli.mjs v1.2.0
// antigravity-cn 补丁器命令行入口：install / uninstall / status / diagnose（支持 minimal/full）。
// 默认指向本机真实安装目录；验证时须通过 --install-dir 与 --data-dir 指向沙箱副本。

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { EXIT_CODES, PatchError, usageError } from "./src/errors.mjs";
import { runInstall } from "./src/install.mjs";
import { runDiagnose, runStatus } from "./src/inspect.mjs";
import { createLogger } from "./src/logger.mjs";
import { loadBaseline } from "./src/baseline.mjs";
import {
  getDefaultBaselineFile,
  getDefaultDataDir,
  getDefaultInstallDir,
  getDefaultLocalesDir,
  getDefaultRuntimeDir,
  getDataPaths,
  getInstallPaths,
  resolveUserPath,
} from "./src/paths.mjs";
import { runUninstall } from "./src/uninstall.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const TOOL_VERSION = JSON.parse(fs.readFileSync(path.join(ROOT, "package.json"), "utf8")).version;

const HELP = `agcn v${TOOL_VERSION} — Antigravity 简体中文补丁工具（非官方）

用法：agcn <command> [options]

命令：
  install      检测、备份并安装补丁（已打补丁则零写入；更新后自动重打）
  uninstall    校验备份并还原；若应用已更新则仅清理过期清单与备份
  status       只读查询当前安装状态与哈希
  diagnose     只读输出环境、路径、基线、锚点与进程信息

选项：
  --install-dir <path>  覆盖 Antigravity 安装目录（默认 ${getDefaultInstallDir()}）
  --data-dir <path>     覆盖补丁工具数据目录（默认 ${getDefaultDataDir()}）
  --baseline <path>     覆盖应用适配基线文件（默认 ${getDefaultBaselineFile()}）
  --mode <minimal|full> 安装模式（默认 minimal；full 含主进程壳层中文汉化）
  --json                以 JSON 输出命令结果（错误时向 stderr 输出 JSON）
  -h, --help            显示帮助
  -v, --version         显示版本

退出码：0 成功；1 用法错误；2 内部错误；10 不兼容；11 应用运行中；
        12 校验失败；13 IO 失败；14 未安装。
`;

export function parseArgs(argv) {
  const options = { json: false, mode: "minimal" };
  let command = null;
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--json") options.json = true;
    else if (arg === "-h" || arg === "--help") options.help = true;
    else if (arg === "-v" || arg === "--version") options.version = true;
    else if (["--install-dir", "--data-dir", "--baseline", "--mode"].includes(arg)) {
      const key = arg.slice(2).replace(/-([a-z])/g, (_, c) => c.toUpperCase());
      const value = argv[++i];
      if (!value || value.startsWith("--")) throw usageError(`选项 ${arg} 缺少参数值`);
      options[key] = value;
    } else if (!command && !arg.startsWith("-")) command = arg;
    else throw usageError(`未知参数：${arg}`);
  }
  return { command, options };
}

function printResult(result, options, textFormatter) {
  if (options.json) console.log(JSON.stringify(result, null, 2));
  else console.log(textFormatter(result));
}

export async function main(argv = process.argv.slice(2), deps = {}) {
  const { command, options } = parseArgs(argv);
  if (options.version) {
    console.log(TOOL_VERSION);
    return EXIT_CODES.OK;
  }
  if (options.help || !command || command === "help") {
    process.stdout.write(HELP);
    return EXIT_CODES.OK;
  }
  if (!["install", "uninstall", "status", "diagnose"].includes(command)) {
    throw usageError(`未知命令：${command}`);
  }
  if (!["minimal", "full"].includes(options.mode)) {
    throw usageError("--mode 仅支持 minimal 或 full");
  }

  const installPaths = getInstallPaths(resolveUserPath(options.installDir, getDefaultInstallDir()));
  const dataPaths = getDataPaths(resolveUserPath(options.dataDir, getDefaultDataDir()));
  const baselineFile = resolveUserPath(options.baseline, getDefaultBaselineFile());
  const logger = createLogger(dataPaths.logFile);

  let result;
  if (command === "install") {
    const baseline = loadBaseline(baselineFile);
    result = runInstall({
      installPaths,
      dataPaths,
      baseline,
      options: {
        mode: options.mode,
        runtimeDir: getDefaultRuntimeDir(),
        localesDir: getDefaultLocalesDir(),
      },
      toolVersion: TOOL_VERSION,
      logger,
      deps,
    });
  } else if (command === "uninstall") {
    result = runUninstall({ installPaths, dataPaths, logger, deps });
  } else if (command === "status") {
    result = runStatus({ installPaths, dataPaths });
  } else {
    result = runDiagnose({ installPaths, dataPaths, baselineFile, toolVersion: TOOL_VERSION, deps });
  }

  const formatter = (r) => {
    if (command === "status") return `状态：${r.status}｜版本：${r.appVersion ?? "未知"}｜备份完好：${r.backupIntact ? "是" : "否"}`;
    if (command === "diagnose") return `诊断：基线=${r.baselineExists ? "存在" : "缺失"}｜版本=${r.detectedVersion ?? "未知"}｜锚点=${r.anchorsOk ? "正常" : "异常"}｜运行中进程=${r.runningProcesses.length}`;
    return `结果：${r.status}｜版本：${r.appVersion ?? "未知"}`;
  };
  printResult(result, options, formatter);
  return EXIT_CODES.OK;
}

// 统一错误描述与格式化：--json 时输出稳定 JSON（stderr），便于脚本解析退出码与原因
export function describeError(err) {
  if (err instanceof PatchError) return { exitCode: err.exitCode, message: err.message };
  const detail = err && err.message ? err.message : String(err);
  return { exitCode: EXIT_CODES.INTERNAL, message: `内部错误：${detail}` };
}

export function formatCliError(err, { json = false } = {}) {
  const { exitCode, message } = describeError(err);
  if (json) return JSON.stringify({ error: { exitCode, message } }, null, 2);
  return `错误：${message}`;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((err) => {
    const json = process.argv.slice(2).includes("--json");
    console.error(formatCliError(err, { json }));
    process.exitCode = describeError(err).exitCode;
  });
}
