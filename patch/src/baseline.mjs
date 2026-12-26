// patch/src/baseline.mjs v1.0.0
// 应用版本适配基线（manifests/*.json）：版本范围、基线哈希与注入锚点。

import fs from "node:fs";
import { incompatible } from "./errors.mjs";

export function loadBaseline(baselineFile) {
  let baseline;
  try {
    baseline = JSON.parse(fs.readFileSync(baselineFile, "utf8"));
  } catch {
    throw incompatible("无法读取应用适配基线文件", { baselineFile });
  }
  if (!baseline || baseline.schema !== 1) {
    throw incompatible("应用适配基线 schema 不受支持", { baselineFile });
  }
  if (typeof baseline.baselineId !== "string" || !baseline.baselineId) {
    throw incompatible("应用适配基线缺少 baselineId", { baselineFile });
  }
  if (typeof baseline.supportedVersionPattern !== "string") {
    throw incompatible("应用适配基线缺少 supportedVersionPattern", { baselineFile });
  }
  const regex = new RegExp(baseline.supportedVersionPattern);
  if (!baseline.anchors || typeof baseline.anchors.mainJsSetupCall !== "string") {
    throw incompatible("应用适配基线缺少注入锚点定义", { baselineFile });
  }
  return { ...baseline, _versionRegex: regex, _file: baselineFile };
}

export function isVersionSupported(baseline, appVersion) {
  if (typeof appVersion !== "string" || !appVersion) return false;
  return baseline._versionRegex.test(appVersion);
}

export function matchesBaselineAsar(baseline, sha256) {
  return Boolean(baseline.asar && baseline.asar.sha256 === sha256);
}

export function assertVersionSupported(baseline, appVersion) {
  if (!isVersionSupported(baseline, appVersion)) {
    throw incompatible(
      `当前 Antigravity 版本 ${appVersion || "未知"} 不在支持范围（基线 ${baseline.appVersion}，支持 ${baseline.supportedVersionPattern}），未做任何写入。`,
      { appVersion, baselineId: baseline.baselineId },
    );
  }
}
