// patch/src/logger.mjs v1.1.0
// 操作日志：写入工具数据目录的 logs/patch.log，仅记录动作/状态/哈希/版本。
// 脱敏：去除控制字符，屏蔽常见凭据模式，替换用户目录/用户名为占位符，不记录账号与凭据原文。

import fs from "node:fs";
import os from "node:os";
import path from "node:path";

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function redactSecrets(text) {
  return text
    .replace(/\b(Bearer|Basic)\s+[A-Za-z0-9._~+/=-]+/gi, "$1 [redacted]")
    .replace(/\b(token|password|passwd|secret|api[_-]?key|authorization|cookie)\s*([=:])\s*(?!Bearer\b|Basic\b)([^\s,;&]+)/gi, "$1$2[redacted]")
    .replace(/([?&](?:token|key|secret|password|sig)=)[^&\s]+/gi, "$1[redacted]");
}

function redactPaths(text) {
  let out = text;
  const home = os.homedir();
  if (home) {
    const variants = new Set([home, home.replace(/\\/g, "/")]);
    for (const variant of variants) {
      out = out.replace(new RegExp(escapeRegExp(variant), "gi"), "%USERPROFILE%");
    }
  }
  // 兜底：即使日志来自其他机器/其他用户目录，也屏蔽用户名段
  out = out.replace(/([A-Za-z]:[\\/]Users[\\/])[^\\/\s"'<>|]+/gi, "$1%USER%");
  out = out.replace(/([\\/](?:home|Users)[\\/])[^\\/\s"'<>|]+/g, "$1%USER%");
  return out;
}

function sanitizeText(value, maxLen = 400) {
  const cleaned = String(value ?? "")
    .replace(/[\u0000-\u001f\u007f]/g, " ")
    .replace(/[\r\n]+/g, " ")
    .trim();
  const redacted = redactPaths(redactSecrets(cleaned));
  return redacted.length > maxLen ? `${redacted.slice(0, maxLen)}…` : redacted;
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
