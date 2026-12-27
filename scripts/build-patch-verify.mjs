// scripts/build-patch-verify.mjs v1.0.1
// 合成 asar 夹具上的补丁构建门禁：锚点/语法/残留标记/模式差异校验 + CLI 完整生命周期验证。
// 夹具仅用于 CI 与本地构建验证，不含任何 Antigravity 官方文件，产物不可作为真实应用补丁安装。

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";
import { main } from "../patch/cli.mjs";
import { listFiles, parseAsar, readEntry } from "../patch/src/asar.mjs";
import { sha256Buffer, sha256File } from "../patch/src/hash.mjs";
import { buildPatchedAsar } from "../patch/src/inject-build.mjs";
import { ANCHORS, MAIN_TEMPLATE, makeAsar } from "../tests/helpers/asar-fixture.mjs";

const NO_RUNNING = { assertAppNotRunning: () => [], listRunningAppProcesses: () => [] };

function assertBuiltAsar(buf, mode, anchors) {
  const parsed = parseAsar(buf);
  const entries = listFiles(parsed.header);
  const paths = new Set(entries.map((item) => item.path));
  for (const item of entries) {
    if (!item.path.endsWith(".js")) continue;
    const text = readEntry(buf, parsed, item.path).toString("utf8");
    assert.doesNotMatch(text, /\/\*__AGCN_/, `${mode} 残留构建标记：${item.path}`);
    assert.doesNotThrow(() => new vm.Script(text), `${mode} 脚本语法错误：${item.path}`);
  }
  const mainText = readEntry(buf, parsed, "dist/main.js").toString("utf8");
  const required = [
    "dist/preload.js",
    "dist/agy-i18n-translator.js",
    "dist/agy-i18n-core.js",
  ];
  if (mode === "minimal") {
    assert.equal(mainText, MAIN_TEMPLATE, "minimal 不应改写 dist/main.js");
    assert.equal(paths.has("dist/agy-i18n-main.js"), false, "minimal 不应新增主进程模块");
  } else {
    required.push(
      "dist/main.js",
      "dist/agy-i18n-main.js",
      "dist/agy-i18n-main-menu.js",
      "dist/agy-i18n-main-shell.js",
      "dist/computer/computerTray.js",
      "dist/computer/desktopTrayController.js",
    );
    assert.equal(mainText.split(anchors.mainJsEarlyHook).length - 1, 1, "早期装载锚点应唯一");
    assert.equal(mainText.split(anchors.mainJsSetupCall).length - 1, 1, "菜单调用锚点应唯一");
    assert.equal((mainText.match(/agcn: L2 主进程壳层装载/g) || []).length, 1);
    assert.equal((mainText.match(/agcn: L2 菜单本地化应用/g) || []).length, 1);
    assert.match(readEntry(buf, parsed, "dist/computer/computerTray.js").toString("utf8"), /智能体需要您的确认/);
  }
  for (const rel of required) assert.ok(paths.has(rel), `${mode} 缺少文件：${rel}`);
  return {
    originalSha256: sha256Buffer(makeAsar("2.43.1")),
    patchedSha256: sha256Buffer(buf),
    patchedBytes: buf.length,
    jsFilesChecked: entries.filter((item) => item.path.endsWith(".js")).length,
    requiredFiles: required,
  };
}

async function runCli(args) {
  const logs = [];
  const origLog = console.log;
  const origErr = console.error;
  console.log = (...parts) => logs.push(parts.join(" "));
  console.error = (...parts) => logs.push(parts.join(" "));
  try {
    const code = await main(args, NO_RUNNING);
    return { code, json: JSON.parse(logs.join("\n")) };
  } finally {
    console.log = origLog;
    console.error = origErr;
  }
}

async function verifyLifecycle({ sandboxDir, baseline, original, runtimeDir, localesDir, toolVersion }) {
  const installDir = path.join(sandboxDir, "install");
  const dataDir = path.join(sandboxDir, "data");
  const asarPath = path.join(installDir, "resources", "app.asar");
  fs.mkdirSync(path.dirname(asarPath), { recursive: true });
  const fixtureBaseline = {
    ...baseline,
    asar: { sha256: sha256Buffer(original), size: original.length },
  };
  const baselineFile = path.join(sandboxDir, "baseline.json");
  fs.writeFileSync(baselineFile, JSON.stringify(fixtureBaseline, null, 2));
  const args = ["--install-dir", installDir, "--data-dir", dataDir, "--baseline", baselineFile, "--json"];
  const results = {};
  for (const mode of ["minimal", "full"]) {
    fs.rmSync(dataDir, { recursive: true, force: true });
    fs.writeFileSync(asarPath, original);
    const installed = await runCli(["install", "--mode", mode, ...args]);
    assert.equal(installed.code, 0);
    assert.equal(installed.json.status, "patched");
    assert.equal(installed.json.manifest.toolVersion, toolVersion);
    assert.equal(installed.json.manifest.mode, mode);
    const patchedHash = sha256File(asarPath);
    assert.equal(patchedHash, installed.json.manifest.patchedSha256);
    assert.equal((await runCli(["status", ...args])).json.status, "patched");
    assert.equal((await runCli(["diagnose", ...args])).json.anchorsOk, true);
    assert.equal((await runCli(["install", "--mode", mode, ...args])).json.status, "already-patched");
    assert.equal(sha256File(asarPath), patchedHash);
    const removed = await runCli(["uninstall", ...args]);
    assert.equal(removed.code, 0);
    assert.equal(removed.json.status, "restored");
    assert.equal(sha256File(asarPath), sha256Buffer(original), `${mode} 卸载还原哈希不一致`);
    results[mode] = {
      status: installed.json.status,
      modifiedFiles: installed.json.manifest.modifiedFiles.length,
      patchedSha256: patchedHash,
      restoredSha256: sha256File(asarPath),
      steps: ["install", "status", "diagnose", "already-patched", "uninstall"],
    };
  }
  return results;
}

export async function verifyPatchBuild({ root, baseline, toolVersion, sandboxDir }) {
  for (const [key, anchor] of Object.entries(ANCHORS)) {
    assert.equal(baseline.anchors?.[key], anchor, `合成夹具锚点与基线漂移：${key}`);
  }
  const runtimeDir = path.join(root, "patch", "runtime");
  const localesDir = path.join(root, "locales", "zh-CN");
  const original = makeAsar(baseline.appVersion);
  const parsed = parseAsar(original);
  const modes = {};
  for (const mode of ["minimal", "full"]) {
    const patched = buildPatchedAsar({ asarBuffer: original, parsed, runtimeDir, localesDir, mode, anchors: baseline.anchors });
    modes[mode] = assertBuiltAsar(patched, mode, baseline.anchors);
    modes[mode].originalBytes = original.length;
  }
  const lifecycle = await verifyLifecycle({ sandboxDir, baseline, original, toolVersion });
  return {
    toolVersion,
    baselineId: baseline.baselineId,
    appVersion: baseline.appVersion,
    fixtureOnly: true,
    note: "构建验证基于 tests/helpers/asar-fixture.mjs 合成夹具，不含 Antigravity 官方文件；产物不可作为真实应用补丁安装。",
    modes,
    lifecycle,
  };
}
