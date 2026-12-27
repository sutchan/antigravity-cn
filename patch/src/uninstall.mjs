// patch/src/uninstall.mjs v1.1.0
// 卸载还原与更新后清理：仅当当前哈希等于 patchedSha256 才还原；否则区分「已是原版」「应用已更新」「未知改动」三种情况。

import fs from "node:fs";
import { parseAsar, readEntry } from "./asar.mjs";
import { atomicWriteFile, readFileIfExists, removeFileIfExists } from "./atomic.mjs";
import { notInstalled, verifyFailed } from "./errors.mjs";
import { sha256Buffer, sha256File } from "./hash.mjs";
import { readManifestState } from "./manifest.mjs";
import { assertAppNotRunning } from "./process-check.mjs";

function readAsarVersion(asarPath) {
  try {
    const buffer = fs.readFileSync(asarPath);
    const parsed = parseAsar(buffer);
    const pkg = JSON.parse(readEntry(buffer, parsed, "package.json").toString("utf8"));
    return typeof pkg.version === "string" && pkg.version ? pkg.version : null;
  } catch {
    return null;
  }
}

function cleanupStale(dataPaths, logger, currentHash, reason) {
  // 应用已更新或 asar 已是原版：只清理过期清单与备份，禁止用旧备份覆盖当前文件
  removeFileIfExists(dataPaths.manifestFile);
  removeFileIfExists(dataPaths.backupFile);
  logger.info("uninstall", `cleanup-only（${reason}）：不覆盖当前 app.asar`, { currentSha256: currentHash });
  return { status: "cleanup-only", reason, currentSha256: currentHash };
}

export function runUninstall({ installPaths, dataPaths, logger, deps = {} }) {
  const checkRunning = deps.assertAppNotRunning || assertAppNotRunning;
  const manifestState = readManifestState(dataPaths.manifestFile);
  if (manifestState.state === "missing") {
    throw notInstalled("未检测到补丁清单，无需卸载");
  }
  if (manifestState.state === "invalid") {
    // 清单损坏无法校验备份与补丁状态：拒绝卸载并保留现场，避免误删唯一备份
    throw verifyFailed("补丁清单损坏，无法安全卸载；已保留备份与清单，未做任何写入");
  }
  const manifest = manifestState.manifest;
  const currentHash = sha256File(installPaths.asarPath);
  checkRunning();

  if (manifest.patchedSha256 !== currentHash) {
    if (currentHash === manifest.originalSha256) {
      return cleanupStale(dataPaths, logger, currentHash, "already-original");
    }
    const currentVersion = readAsarVersion(installPaths.asarPath);
    if (currentVersion && currentVersion !== manifest.appVersion) {
      return cleanupStale(dataPaths, logger, currentHash, "app-updated");
    }
    throw verifyFailed(
      `app.asar 哈希与清单记录不一致（版本 ${currentVersion ?? "未知"}），无法判定来源；已保留备份与清单，未做任何写入`,
    );
  }

  const backup = readFileIfExists(dataPaths.backupFile);
  if (!backup) throw verifyFailed("备份文件缺失，拒绝还原");
  if (sha256Buffer(backup) !== manifest.backupSha256) {
    throw verifyFailed("备份哈希与清单不一致，拒绝还原");
  }

  const patchedBackup = fs.readFileSync(installPaths.asarPath);
  atomicWriteFile(installPaths.asarPath, backup);
  const restoredHash = sha256File(installPaths.asarPath);
  if (restoredHash !== manifest.originalSha256) {
    atomicWriteFile(installPaths.asarPath, patchedBackup);
    throw verifyFailed("还原后哈希与原版不一致，已回滚到补丁状态");
  }
  removeFileIfExists(dataPaths.manifestFile);
  removeFileIfExists(dataPaths.backupFile);
  logger.info("uninstall", "restored：还原后哈希与原版一致", { sha256: restoredHash });
  return { status: "restored", sha256: restoredHash, appVersion: manifest.appVersion };
}
