// patch/src/paths.mjs v1.0.0
// 默认安装目录、补丁工具数据目录（安装目录之外）与仓库基线路径解析。

import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { notInstalled, usageError } from "./errors.mjs";

const MODULE_DIR = path.dirname(fileURLToPath(import.meta.url));
export const PROJECT_ROOT = path.resolve(MODULE_DIR, "..", "..");

export function getDefaultInstallDir() {
  if (process.platform === "win32") {
    const localAppData = process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local");
    return path.join(localAppData, "Programs", "antigravity");
  }
  return path.join(os.homedir(), ".local", "share", "antigravity");
}

export function getDefaultDataDir() {
  if (process.platform === "win32") {
    const localAppData = process.env.LOCALAPPDATA || path.join(os.homedir(), "AppData", "Local");
    return path.join(localAppData, "antigravity-cn");
  }
  return path.join(os.homedir(), ".antigravity-cn");
}

export function resolveUserPath(input, fallback) {
  const raw = input === undefined || input === null || input === "" ? fallback : input;
  if (typeof raw !== "string" || raw.includes("\0")) {
    throw usageError("路径参数无效");
  }
  return path.resolve(raw);
}

export function getDataPaths(dataDir) {
  return {
    dataDir,
    backupDir: path.join(dataDir, "backup"),
    backupFile: path.join(dataDir, "backup", "app.asar"),
    manifestFile: path.join(dataDir, "manifest.json"),
    logDir: path.join(dataDir, "logs"),
    logFile: path.join(dataDir, "logs", "patch.log"),
  };
}

export function getInstallPaths(installDir) {
  const resourcesDir = path.join(installDir, "resources");
  return {
    installDir,
    resourcesDir,
    asarPath: path.join(resourcesDir, "app.asar"),
    unpackedDir: path.join(resourcesDir, "app.asar.unpacked"),
  };
}

export function getDefaultBaselineFile() {
  return path.join(PROJECT_ROOT, "manifests", "baseline-2.43.1.json");
}

export function getDefaultLocalesDir() {
  return path.join(PROJECT_ROOT, "locales", "zh-CN");
}

export function getDefaultRuntimeDir() {
  return path.join(PROJECT_ROOT, "patch", "runtime");
}

export function getAppStoragePath() {
  if (process.platform === "win32") {
    const appData = process.env.APPDATA || path.join(os.homedir(), "AppData", "Roaming");
    return path.join(appData, "Antigravity", "app_storage.json");
  }
  return path.join(os.homedir(), ".config", "Antigravity", "app_storage.json");
}

export function assertInstallDirUsable(installDir) {
  const paths = getInstallPaths(installDir);
  if (!paths.asarPath || !paths.installDir) {
    throw notInstalled("未找到安装目录");
  }
  return paths;
}
