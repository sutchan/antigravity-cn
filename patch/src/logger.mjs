// patch/src/logger.mjs v1.0.0
// 操作日志：写入工具数据目录的 logs/patch.log，仅记录动作/状态/哈希/版本，不含账号与凭据。

import fs from "node:fs";
import path from "node:path";

function sanitizeText(value, maxLen = 400) {
  const text = String(value ?? "")
    .replace(/[\u0000-\u001f\u007f]/g, " ")
    .replace(/[\r\n]+/g, " ")
    .trim();
  return text.length > maxLen ? `${text.slice(0, maxLen)}…` : text;
}

function sanitizeMeta(meta) {
  if (!meta || typeof meta !== "object") return undefined;
  const out = {};
  for (const [key, value] of Object.entries(meta)) {
    if (value === undefined) continue;
    if (typeof value === "string") out[key] = sanitizeText(value);
    else if (typeof value === "number" || typeof value === "boolean") out[key] = value;
    else if (Array.isArray(value)) out[key] = value.map((item) => sanitizeText(item));
  }
  return out;
}

export function createLogger(logFile, { sink = null } = {}) {
  function write(level, action, message, meta) {
    const safeMeta = sanitizeMeta(meta);
    const line = `[${new Date().toISOString()}] [${level}] ${sanitizeText(action, 60)}: ${sanitizeText(message)}${safeMeta ? ` ${JSON.stringify(safeMeta)}` : ""}`;
    if (typeof sink === "function") {
      try {
        sink(line);
      } catch {
        // 输出回调异常不影响主流程
      }
    }
    if (!logFile) return;
    try {
      fs.mkdirSync(path.dirname(logFile), { recursive: true });
      fs.appendFileSync(logFile, `${line}\n`, "utf8");
    } catch {
      // 日志写入失败不阻断补丁核心流程
    }
  }
  return {
    info: (action, message, meta) => write("INFO", action, message, meta),
    warn: (action, message, meta) => write("WARN", action, message, meta),
    error: (action, message, meta) => write("ERROR", action, message, meta),
  };
}

export function createNullLogger() {
  return { info() {}, warn() {}, error() {} };
}
