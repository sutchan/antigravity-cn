// patch/src/install.mjs v1.0.1
// 安装/重打编排：版本与哈希校验、备份、原子写入、失败回滚与清单更新。
// 任何校验失败都必须零写入，不触碰真实安装目录外的用户数据。

import fs from "node:fs";
import { parseAsar, readEntry } from "./asar.mjs";
import { atomicWriteFile, readFileIfExists, removeFileIfExists } from "./atomic.mjs";
import { assertVersionSupported, matchesBaselineAsar } from "./baseline.mjs";
import { incompatible, verifyFailed } from "./errors.mjs";
import { sha256Buffer, sha256File } from "./hash.mjs";
import { buildPatchedAsar } from "./inject-build.mjs";
import { buildManifest, readManifest, writeManifestAtomic } from "./manifest.mjs";
import { assertAppNotRunning } from "./process-check.mjs";

const MODIFIED_FILES = ["dist/preload.js", "dist/agy-i18n-translator.js", "dist/agy-i18n-core.js"];

function readAppVersion(asarBuffer, parsed) {
  try {
    const pkg = JSON.parse(readEntry(asarBuffer, parsed, "package.json").toString("utf8"));
    if (typeof pkg.version === "string" && pkg.version) return pkg.version;
  } catch {
    // 缺少 package.json 时按不兼容处理，不猜测版本
  }
  throw incompatible("app.asar 中缺少可识别的 package.json 版本，未做任何写入");
}

function assertAnchor(asarBuffer, parsed, baseline) {
  const anchor = baseline.anchors.mainJsSetupCall;
  if (baseline.mode === "minimal") return;
  try {
    const main = readEntry(asarBuffer, parsed, "dist/main.js").toString("utf8");
    if (!main.includes(anchor)) throw incompatible("主进程锚点缺失，未做任何写入");
  } catch (err) {
    if (err && err.exitCode) throw err;
    throw incompatible("主进程锚点缺失，未做任何写入");
  }
}

function writeWithRollback({ installPaths, dataPaths }, asarBuffer, patchedBuffer, manifest, oldBackup, oldManifest, logger) {
  const rollback = () => {
    try {
      if (oldBackup === null) removeFileIfExists(dataPaths.backupFile);
      else atomicWriteFile(dataPaths.backupFile, oldBackup);
      atomicWriteFile(installPaths.asarPath, asarBuffer);
      if (oldManifest === null) removeFileIfExists(dataPaths.manifestFile);
      else atomicWriteFile(dataPaths.manifestFile, oldManifest);
    } catch (err) {
      logger.error("rollback", "回滚写入失败，请检查备份与权限", { error: err.message });
    }
  };
  try {
    atomicWriteFile(dataPaths.backupFile, asarBuffer);
    const backupHash = sha256File(dataPaths.backupFile);
    if (backupHash !== sha256Buffer(asarBuffer)) throw verifyFailed("备份哈希校验失败");
    atomicWriteFile(installPaths.asarPath, patchedBuffer);
    const patchedHash = sha256File(installPaths.asarPath);
    if (patchedHash !== sha256Buffer(patchedBuffer)) throw verifyFailed("补丁后哈希校验失败");
    const finalManifest = { ...manifest, backupSha256: backupHash, patchedSha256: patchedHash };
    writeManifestAtomic(dataPaths.manifestFile, finalManifest);
    return finalManifest;
  } catch (err) {
    rollback();
    throw err;
  }
}

export function runInstall({ installPaths, dataPaths, baseline, options, toolVersion, logger, deps = {} }) {
  const checkRunning = deps.assertAppNotRunning || assertAppNotRunning;
  const currentHash = sha256File(installPaths.asarPath);
  const oldManifest = readManifest(dataPaths.manifestFile);
  if (oldManifest && oldManifest.patchedSha256 === currentHash) {
    logger.info("install", "already-patched：零写入", { sha256: currentHash });
    return { status: "already-patched", sha256: currentHash, manifest: oldManifest };
  }

  let asarBuffer;
  let parsed;
  let appVersion;
  try {
    asarBuffer = fs.readFileSync(installPaths.asarPath);
    parsed = parseAsar(asarBuffer);
    appVersion = readAppVersion(asarBuffer, parsed);
  } catch (err) {
    if (err && err.exitCode) throw err;
    throw verifyFailed(`无法解析 app.asar：${err.message}`);
  }
  assertVersionSupported(baseline, appVersion);
  assertAnchor(asarBuffer, parsed, baseline);

  const repatch = Boolean(oldManifest);
  if (!repatch && !matchesBaselineAsar(baseline, currentHash)) {
    throw incompatible("app.asar 哈希与适配基线不一致，未做任何写入", { sha256: currentHash });
  }
  checkRunning();

  const patchedBuffer = buildPatchedAsar({
    asarBuffer,
    parsed,
    runtimeDir: options.runtimeDir,
    localesDir: options.localesDir,
  });
  const manifest = buildManifest({
    toolVersion,
    mode: options.mode || "minimal",
    appVersion,
    originalSha256: currentHash,
    patchedSha256: sha256Buffer(patchedBuffer),
    backupSha256: currentHash,
    modifiedFiles: MODIFIED_FILES,
    baselineId: baseline.baselineId,
    fromVersion: repatch ? oldManifest.appVersion : null,
  });
  const oldBackup = readFileIfExists(dataPaths.backupFile);
  const oldManifestRaw = readFileIfExists(dataPaths.manifestFile);
  writeWithRollback({ installPaths, dataPaths }, asarBuffer, patchedBuffer, manifest, oldBackup, oldManifestRaw, logger);
  logger.info("install", repatch ? "repatch-after-update 完成" : "patched 完成", {
    appVersion,
    sha256: manifest.patchedSha256,
  });
  return { status: repatch ? "repatch-after-update" : "patched", appVersion, manifest };
}
