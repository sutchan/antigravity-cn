// patch/src/process-check.mjs v1.0.0
// 检测 Antigravity 相关进程：运行中必须中止写入，不强杀用户进程。

import { execFileSync } from "node:child_process";
import { EXIT_CODES, PatchError } from "./errors.mjs";

const TARGET_PROCESS_NAMES = new Set(["antigravity.exe", "language_server.exe"]);

export function parseTasklistOutput(text) {
  const found = new Set();
  const matches = String(text ?? "").matchAll(/^"([^"]+)"/gm);
  for (const match of matches) {
    const name = match[1].trim();
    if (TARGET_PROCESS_NAMES.has(name.toLowerCase())) {
      found.add(name);
    }
  }
  return [...found];
}

export function listRunningAppProcesses({
  exec = execFileSync,
  platform = process.platform,
} = {}) {
  if (platform !== "win32") {
    return [];
  }
  try {
    const output = exec("tasklist", ["/NH", "/FO", "CSV"], {
      encoding: "utf8",
      windowsHide: true,
      timeout: 10000,
    });
    return parseTasklistOutput(output);
  } catch {
    // tasklist 不可用时依赖写入阶段的文件占用错误与回滚兜底
    return [];
  }
}

export function assertAppNotRunning(listRunning = listRunningAppProcesses) {
  let running = [];
  try {
    running = listRunning() || [];
  } catch {
    running = [];
  }
  if (Array.isArray(running) && running.length > 0) {
    throw new PatchError(
      EXIT_CODES.APP_RUNNING,
      `检测到 Antigravity 相关进程正在运行：${running.join("、")}。请完全退出应用后重试。`,
      { running },
    );
  }
  return running;
}
