// patch/src/install.mjs v1.3.0
// 安装/重打编排：版本与哈希校验、备份、原子写入、失败回滚与清单更新（支持 minimal/full）。
// 任何校验失败都必须零写入，不触碰真实安装目录外的用户数据。

import fs from "node:fs";
import { parseAsar, readEntry } from "./asar.mjs";
import { atomicWriteFile, readFileIfExists, removeFileIfExists } from "./atomic.mjs";
import { assertVersionSupported, matchesBaselineAsar } from "./baseline.mjs";
import { incompatible, usageError, verifyFailed } from "./errors.mjs";
import { sha256Buffer, sha256File } from "./hash.mjs";
import { buildPatchedAsar } from "./inject-build.mjs";
import { buildManifest, readManifestState, writeManifestAtomic } from "./manifest.mjs";
import { assertAppNotRunning } from "./process-check.mjs";

const MINIMAL_FILES = ["dist/preload.js", "dist/agy-i18n-translator.js", "dist/agy-i18n-core.js"];
const FULL_FILES = [
  ...MINIMAL_FILES,
  "dist/main.js",
  "dist/agy-i18n-main.js",
  "dist/agy-i18n-main-menu.js",
  "dist/agy-i18n-main-shell.js",
  "dist/computer/computerTray.js",
  "dist/computer/desktopTrayController.js",
];

function readAppVersion(asarBuffer, parsed) {
  try {
    const pkg = JSON.parse(readEntry(asarBuffer, parsed, "package.json").toString("utf8"));
    if (typeof pkg.version === "string" && pkg.version) return pkg.version;
  } catch {
    // 缺少 package.json 时按不兼容处理，不猜测版本
  }
  throw incompatible("app.asar 中缺少可识别的 package.json 版本，未做任何写入");
}

function countOccurrences(text, needle) {
  if (!needle) return 0;
  return text.split(needle).length - 1;
}

function assertAnchor(asarBuffer, parsed, baseline, mode) {
  const anchors = baseline.anchors || {};
  try {
    const main = readEntry(asarBuffer, parsed, "dist/main.js").toString("utf8");
    const setupAnchor = anchors.mainJsSetupCall;
    if (mode === "full") {
      if (!setupAnchor || countOccurrences(main, setupAnchor) !== 1) {
        throw incompatible("主进程菜单锚点缺失或重复，未做任何写入");
      }
      const earlyAnchor = anchors.mainJsEarlyHook;
      if (typeof earlyAnchor !== "string" || !earlyAnchor || countOccurrences(main, earlyAnchor) !== 1) {
        throw incompatible("主进程壳层锚点缺失或重复，未做任何写入");
      }
      return;
    }
    if (!setupAnchor || !main.includes(setupAnchor)) throw incompatible("主进程锚点缺失，未做任何写入");
  } catch (err) {
    if (err && err.exitCode) throw err;
    throw incompatible("主进程锚点缺失，未做任何写入");
  }
}

function rollbackStepsFor({ installPaths, dataPaths, atomicWrite, removeIfExists }, asarBuffer, oldBackup, oldManifest) {
  // 每个回滚步骤独立执行：前一步失败不阻断后续步骤，失败明细由调用方返回
  return [
    ["backup", () => (oldBackup === null ? removeIfExists(dataPaths.backupFile) : atomicWrite(dataPaths.backupFile, oldBackup))],
    ["asar", () => atomicWrite(installPaths.asarPath, asarBuffer)],
    ["manifest", () => (oldManifest === null ? removeIfExists(dataPaths.manifestFile) : atomicWrite(dataPaths.manifestFile, oldManifest))],
  ];
}

function runRollback(steps, logger) {
  const failures = [];
  for (const [name, run] of steps) {
    try {
      run();
    } catch (err) {
      failures.push({ step: name, error: err.message });
      logger.error("rollback", `回滚步骤失败：${name}`, { step: name, error: err.message });
    }
  }
  return failures;
}

function writeWithRollback({ installPaths, dataPaths, atomicWrite, removeIfExists }, asarBuffer, patchedBuffer, manifest, oldBackup, oldManifest, logger) {
  const steps = rollbackStepsFor({ installPaths, dataPaths, atomicWrite, removeIfExists }, asarBuffer, oldBackup, oldManifest);
  try {
    atomicWrite(dataPaths.backupFile, asarBuffer);
    const backupHash = sha256File(dataPaths.backupFile);
    if (backupHash !== sha256Buffer(asarBuffer)) throw verifyFailed("备份哈希校验失败");
    atomicWrite(installPaths.asarPath, patchedBuffer);
    const patchedHash = sha256File(installPaths.asarPath);
    if (patchedHash !== sha256Buffer(patchedBuffer)) throw verifyFailed("补丁后哈希校验失败");
    const finalManifest = { ...manifest, backupSha256: backupHash, patchedSha256: patchedHash };
    writeManifestAtomic(dataPaths.manifestFile, finalManifest);
    return finalManifest;
  } catch (err) {
    const failures = runRollback(steps, logger);
    if (failures.length) logger.error("rollback", "回滚步骤存在失败，请检查备份与权限", { failures });
    throw err;
  }
}

export function runInstall({ installPaths, dataPaths, baseline, options, toolVersion, logger, deps = {} }) {
  const checkRunning = deps.assertAppNotRunning || assertAppNotRunning;
  const mode = options.mode || "minimal";
  const currentHash = sha256File(installPaths.asarPath);
  const manifestState = readManifestState(dataPaths.manifestFile);
  const oldManifest = manifestState.manifest;
  if (manifestState.state === "invalid") {
    // 清单损坏时降级为未安装处理：asar 为基线版本则直接重建清单，否则在下方哈希校验拒绝
    logger.warn("install", "补丁清单损坏，按未安装处理", { error: manifestState.error });
  }
  if (oldManifest && oldManifest.patchedSha256 === currentHash) {
    if (oldManifest.mode !== mode) {
      throw usageError(`当前已安装 ${oldManifest.mode} 模式补丁，请先卸载后再以 --mode ${mode} 安装，未做任何写入`);
    }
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
  assertAnchor(asarBuffer, parsed, baseline, mode);

  const repatch = Boolean(oldManifest);
  if (!repatch && !matchesBaselineAsar(baseline, currentHash)) {
    if (manifestState.state === "invalid") {
      throw verifyFailed("补丁清单损坏且 app.asar 与适配基线不一致，无法自动恢复，未做任何写入", { sha256: currentHash });
    }
    throw incompatible("app.asar 哈希与适配基线不一致，未做任何写入", { sha256: currentHash });
  }
  checkRunning();

  const patchedBuffer = buildPatchedAsar({
    asarBuffer,
    parsed,
    runtimeDir: options.runtimeDir,
    localesDir: options.localesDir,
    mode,
    anchors: baseline.anchors,
  });
  const manifest = buildManifest({
    toolVersion,
    mode,
    appVersion,
    originalSha256: currentHash,
    patchedSha256: sha256Buffer(patchedBuffer),
    backupSha256: currentHash,
    modifiedFiles: mode === "full" ? FULL_FILES : MINIMAL_FILES,
    baselineId: baseline.baselineId,
    fromVersion: repatch ? oldManifest.appVersion : null,
  });
  const oldBackup = readFileIfExists(dataPaths.backupFile);
  const oldManifestRaw = readFileIfExists(dataPaths.manifestFile);
  // 测试可注入原子写入/清理实现，用于验证异常回滚路径（默认使用真实实现）
  const atomicWrite = deps.atomicWriteFile || atomicWriteFile;
  const removeIfExists = deps.removeFileIfExists || removeFileIfExists;
  writeWithRollback({ installPaths, dataPaths, atomicWrite, removeIfExists }, asarBuffer, patchedBuffer, manifest, oldBackup, oldManifestRaw, logger);
  logger.info("install", repatch ? "repatch-after-update 完成" : "patched 完成", {
    appVersion,
    sha256: manifest.patchedSha256,
  });
  return { status: repatch ? "repatch-after-update" : "patched", appVersion, manifest };
}
