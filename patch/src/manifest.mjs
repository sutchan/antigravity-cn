// patch/src/manifest.mjs v1.1.0
// 补丁清单（manifest）读写与结构校验；清单固定存放于安装目录之外的工具数据目录。

import fs from "node:fs";
import { atomicWriteFile } from "./atomic.mjs";
import { verifyFailed } from "./errors.mjs";

export const MANIFEST_SCHEMA = 1;

const HEX64 = /^[a-f0-9]{64}$/;
const MODES = new Set(["minimal", "full"]);

export function validateManifest(manifest) {
  const fail = (why) => {
    throw verifyFailed(`补丁清单无效：${why}`);
  };
  if (!manifest || typeof manifest !== "object") fail("不是对象");
  if (manifest.schema !== MANIFEST_SCHEMA) fail("schema 版本不匹配");
  if (typeof manifest.toolVersion !== "string" || !manifest.toolVersion) fail("缺少 toolVersion");
  if (!MODES.has(manifest.mode)) fail("mode 无效");
  if (typeof manifest.appVersion !== "string" || !manifest.appVersion) fail("缺少 appVersion");
  for (const field of ["originalSha256", "patchedSha256", "backupSha256"]) {
    if (!HEX64.test(String(manifest[field] ?? ""))) fail(`${field} 不是有效 SHA-256`);
  }
  if (typeof manifest.backupFile !== "string" || !manifest.backupFile) fail("缺少 backupFile");
  if (!Array.isArray(manifest.modifiedFiles) || manifest.modifiedFiles.length === 0) {
    fail("modifiedFiles 为空");
  }
  if (typeof manifest.patchedAt !== "string" || !manifest.patchedAt) fail("缺少 patchedAt");
  return manifest;
}

// 容错读取：清单缺失/损坏不抛异常，由调用方按 state 决定降级策略
export function readManifestState(manifestFile) {
  let raw;
  try {
    raw = fs.readFileSync(manifestFile, "utf8");
  } catch (err) {
    if (err && err.code === "ENOENT") return { state: "missing", manifest: null, error: null };
    return { state: "invalid", manifest: null, error: "无法读取补丁清单" };
  }
  try {
    const parsed = JSON.parse(raw);
    return { state: "ok", manifest: validateManifest(parsed), error: null };
  } catch (err) {
    const message = err && String(err.message || "").startsWith("补丁清单") ? err.message : "补丁清单不是有效 JSON 或结构无效";
    return { state: "invalid", manifest: null, error: message };
  }
}

export function readManifest(manifestFile) {
  const result = readManifestState(manifestFile);
  if (result.state === "ok") return result.manifest;
  if (result.state === "missing") return null;
  throw verifyFailed(result.error);
}

export function writeManifestAtomic(manifestFile, manifest) {
  const valid = validateManifest(manifest);
  atomicWriteFile(manifestFile, `${JSON.stringify(valid, null, 2)}\n`);
}

export function buildManifest({
  toolVersion,
  mode,
  appVersion,
  originalSha256,
  patchedSha256,
  backupSha256,
  modifiedFiles,
  baselineId,
  fromVersion = null,
}) {
  return validateManifest({
    schema: MANIFEST_SCHEMA,
    toolVersion,
    mode,
    appVersion,
    originalSha256,
    patchedSha256,
    backupSha256,
    backupFile: "backup/app.asar",
    modifiedFiles: [...modifiedFiles].sort(),
    baselineId,
    fromVersion,
    configKeysChanged: [],
    patchedAt: new Date().toISOString(),
  });
}
