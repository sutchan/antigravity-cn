// patch/src/uninstall.mjs v1.0.1
// 卸载还原与更新后清理：仅当当前哈希等于 patchedSha256 才还原；否则只清理过期清单与备份。

import fs from "node:fs";
import { atomicWriteFile, readFileIfExists, removeFileIfExists } from "./atomic.mjs";
import { notInstalled, verifyFailed } from "./errors.mjs";
import { sha256Buffer, sha256File } from "./hash.mjs";
import { readManifest } from "./manifest.mjs";
import { assertAppNotRunning } from "./process-check.mjs";

export function runUninstall({ installPaths, dataPaths, logger, deps = {} }) {
  const checkRunning = deps.assertAppNotRunning || assertAppNotRunning;
  const manifest = readManifest(dataPaths.manifestFile);
  if (!manifest) {
    throw notInstalled("未检测到补丁清单，无需卸载");
  }
  const currentHash = sha256File(installPaths.asarPath);
  checkRunning();

  if (manifest.patchedSha256 !== currentHash) {
    // 应用已更新替换 app.asar：只清理过期清单与备份，禁止用旧备份覆盖新版文件
    removeFileIfExists(dataPaths.manifestFile);
    removeFileIfExists(dataPaths.backupFile);
    logger.info("uninstall", "cleanup-only：不覆盖新版 app.asar", { currentSha256: currentHash });
    return { status: "cleanup-only", currentSha256: currentHash };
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
