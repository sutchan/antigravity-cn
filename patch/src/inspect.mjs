// patch/src/inspect.mjs v1.2.0
// 只读状态查询与诊断：不修改安装目录、备份与清单，输出经脱敏的路径/哈希/版本信息。

import fs from "node:fs";
import { parseAsar, readEntry } from "./asar.mjs";
import { readFileIfExists } from "./atomic.mjs";
import { loadBaseline } from "./baseline.mjs";
import { sha256Buffer, sha256File, shortHash } from "./hash.mjs";
import { readManifestState } from "./manifest.mjs";
import { listRunningAppProcesses } from "./process-check.mjs";

function exists(file) {
  try {
    return fs.existsSync(file);
  } catch {
    return false;
  }
}

export function runStatus({ installPaths, dataPaths }) {
  const manifestState = readManifestState(dataPaths.manifestFile);
  const manifest = manifestState.manifest;
  const asarExists = exists(installPaths.asarPath);
  const currentSha256 = asarExists ? sha256File(installPaths.asarPath) : null;
  const backup = readFileIfExists(dataPaths.backupFile);
  const backupSha256 = backup ? sha256Buffer(backup) : null;
  let status = "not-installed";
  if (manifestState.state === "invalid") status = "manifest-invalid";
  else if (manifest && currentSha256 === manifest.patchedSha256) status = "patched";
  else if (manifest) status = "cleanup-only";
  return {
    status,
    asarExists,
    currentSha256,
    appVersion: manifest?.appVersion ?? null,
    toolVersion: manifest?.toolVersion ?? null,
    mode: manifest?.mode ?? null,
    baselineId: manifest?.baselineId ?? null,
    patchedSha256: manifest?.patchedSha256 ?? null,
    backupIntact: Boolean(manifest && backupSha256 === manifest.backupSha256),
    patchedAt: manifest?.patchedAt ?? null,
    manifestError: manifestState.error ?? null,
  };
}

export function runDiagnose({ installPaths, dataPaths, baselineFile, toolVersion, deps = {} }) {
  const status = runStatus({ installPaths, dataPaths });
  const baselineExists = exists(baselineFile);
  let baselineInfo = null;
  if (baselineExists) {
    try {
      const baseline = loadBaseline(baselineFile);
      baselineInfo = {
        baselineId: baseline.baselineId,
        appVersion: baseline.appVersion,
        supportedVersionPattern: baseline.supportedVersionPattern,
      };
    } catch (err) {
      baselineInfo = { error: err.message };
    }
  }
  let detectedVersion = null;
  let anchorsOk = false;
  if (status.asarExists) {
    try {
      const buffer = fs.readFileSync(installPaths.asarPath);
      const parsed = parseAsar(buffer);
      detectedVersion = JSON.parse(readEntry(buffer, parsed, "package.json").toString("utf8")).version ?? null;
      const preload = readEntry(buffer, parsed, "dist/preload.js").toString("utf8");
      anchorsOk = preload.includes("webFrame");
      if (anchorsOk && status.mode === "full") {
        const main = readEntry(buffer, parsed, "dist/main.js").toString("utf8");
        anchorsOk = main.includes("agcn: L2 主进程壳层装载") && main.includes("agcn: L2 菜单本地化应用");
      }
    } catch {
      anchorsOk = false;
    }
  }
  const running = (deps.listRunning || listRunningAppProcesses)() || [];
  return {
    toolVersion,
    platform: process.platform,
    paths: {
      installDir: installPaths.installDir,
      asarPath: installPaths.asarPath,
      dataDir: dataPaths.dataDir,
      backupFile: dataPaths.backupFile,
      manifestFile: dataPaths.manifestFile,
      logFile: dataPaths.logFile,
      baselineFile,
    },
    baselineExists,
    baselineInfo,
    detectedVersion,
    anchorsOk,
    runningProcesses: running,
    status: {
      ...status,
      currentSha256Short: status.currentSha256 ? shortHash(status.currentSha256) : null,
    },
  };
}
