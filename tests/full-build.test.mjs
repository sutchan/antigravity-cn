// tests/full-build.test.mjs v1.1.0
// full 模式构建与生命周期测试：主进程锚点注入、模块产物、沙箱安装/幂等/卸载还原与不兼容拒绝。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { after, before, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { main } from '../patch/cli.mjs';
import { parseAsar, readEntry } from '../patch/src/asar.mjs';
import { buildMainShellScript, buildPatchedAsar, injectMainShell } from '../patch/src/inject-build.mjs';
import { sha256Buffer, sha256File } from '../patch/src/hash.mjs';
import { ANCHORS, MAIN_TEMPLATE, makeAsar } from './helpers/asar-fixture.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const RUNTIME = path.join(ROOT, 'patch', 'runtime');
const LOCALES = path.join(ROOT, 'locales', 'zh-CN');
const noRunning = { assertAppNotRunning: () => [], listRunningAppProcesses: () => [] };

describe('full 模式主进程壳层构建契约', () => {
  it('主进程模板保留主进程词条标记且展开脚本语法合法', () => {
    const tpl = fs.readFileSync(path.join(RUNTIME, 'agy-i18n-main.js'), 'utf8');
    assert.equal((tpl.match(/\/\*__AGCN_MAIN_PAIRS__\*\/\[\]/g) || []).length, 1);
    assert.match(fs.readFileSync(path.join(RUNTIME, 'main-menu.js'), 'utf8'), /setApplicationMenu/);
    assert.match(fs.readFileSync(path.join(RUNTIME, 'main-shell.js'), 'utf8'), /translateDataUrl/);
    const built = buildMainShellScript({ runtimeDir: RUNTIME, localesDir: LOCALES });
    assert.doesNotMatch(built, /\/\*__AGCN_/);
    assert.ok(built.includes('"未找到二进制文件"'));
    assert.doesNotThrow(() => new vm.Script(built));
    for (const name of ['main-menu.js', 'main-shell.js']) {
      assert.doesNotThrow(() => new vm.Script(fs.readFileSync(path.join(RUNTIME, name), 'utf8')));
    }
  });

  it('injectMainShell 在唯一锚点后注入装载与菜单应用，并拒绝缺失/重复/已注入', () => {
    const injected = injectMainShell(MAIN_TEMPLATE, ANCHORS);
    assert.equal((injected.match(/agcn: L2 主进程壳层装载/g) || []).length, 1);
    assert.equal((injected.match(/agcn: L2 菜单本地化应用/g) || []).length, 1);
    assert.ok(injected.indexOf('install();') > injected.indexOf(ANCHORS.mainJsEarlyHook));
    assert.ok(injected.indexOf('applyMenu();') > injected.indexOf(ANCHORS.mainJsSetupCall));
    assert.doesNotThrow(() => new vm.Script(injected));
    assert.throws(() => injectMainShell('function x() {}\n', ANCHORS), /锚点缺失或重复/);
    assert.throws(() => injectMainShell(`${MAIN_TEMPLATE}${ANCHORS.mainJsSetupCall}\n`, ANCHORS), /锚点缺失或重复/);
    assert.throws(() => injectMainShell(injected, ANCHORS), /拒绝重复补丁/);
    assert.throws(() => injectMainShell(MAIN_TEMPLATE, { mainJsSetupCall: ANCHORS.mainJsSetupCall }), /缺少主进程壳层注入锚点/);
  });

  it('minimal 构建不改写 main.js 且不新增主进程模块', () => {
    const original = makeAsar('2.43.1');
    const parsed = parseAsar(original);
    const out = buildPatchedAsar({ asarBuffer: original, parsed, runtimeDir: RUNTIME, localesDir: LOCALES, mode: 'minimal', anchors: ANCHORS });
    const parsedOut = parseAsar(out);
    assert.equal(readEntry(out, parsedOut, 'dist/main.js').toString('utf8'), MAIN_TEMPLATE);
    assert.equal(parsedOut.header.files.dist.files['agy-i18n-main.js'], undefined);
  });

  it('full 构建写入主进程钩子与模块并保持原锚点与合法语法', () => {
    const original = makeAsar('2.43.1');
    const out = buildPatchedAsar({ asarBuffer: original, parsed: parseAsar(original), runtimeDir: RUNTIME, localesDir: LOCALES, mode: 'full', anchors: ANCHORS });
    const parsedOut = parseAsar(out);
    const mainText = readEntry(out, parsedOut, 'dist/main.js').toString('utf8');
    assert.equal((mainText.match(/agcn: L2 主进程壳层装载/g) || []).length, 1);
    assert.equal((mainText.match(/agcn: L2 菜单本地化应用/g) || []).length, 1);
    assert.doesNotThrow(() => new vm.Script(mainText));
    for (const rel of ['dist/agy-i18n-main.js', 'dist/agy-i18n-main-menu.js', 'dist/agy-i18n-main-shell.js']) {
      const text = readEntry(out, parsedOut, rel).toString('utf8');
      assert.doesNotMatch(text, /\/\*__AGCN_/);
      assert.doesNotThrow(() => new vm.Script(text));
    }
    const trayText = readEntry(out, parsedOut, 'dist/computer/computerTray.js').toString('utf8');
    assert.ok(trayText.includes("'智能体需要您的确认'") && trayText.includes("'智能体需要您的授权'"));
    assert.ok(!trayText.includes('An agent needs your'));
    const controllerText = readEntry(out, parsedOut, 'dist/computer/desktopTrayController.js').toString('utf8');
    for (const zh of ['需要确认', '需要权限', '由您控制', '正在工作']) assert.ok(controllerText.includes(zh));
  });
});

describe('full 模式沙箱生命周期', () => {
  let sandbox;
  let installDir;
  let dataDir;
  let asarPath;
  let baselineFile;
  let original;

  const run = async (args, baseline = baselineFile) => {
    const logs = [];
    const origLog = console.log;
    const origErr = console.error;
    console.log = (...parts) => logs.push(parts.join(' '));
    console.error = (...parts) => logs.push(parts.join(' '));
    try {
      const code = await main([...args, '--install-dir', installDir, '--data-dir', dataDir, '--baseline', baseline, '--json'], noRunning);
      return { code, json: JSON.parse(logs.join('\n')) };
    } catch (err) {
      return { code: err.exitCode || 2, error: err.message };
    } finally {
      console.log = origLog;
      console.error = origErr;
    }
  };

  before(() => {
    fs.mkdirSync(path.join(ROOT, '.tmp'), { recursive: true });
    sandbox = fs.mkdtempSync(path.join(ROOT, '.tmp', 'full-build-'));
    installDir = path.join(sandbox, 'install');
    dataDir = path.join(sandbox, 'data');
    asarPath = path.join(installDir, 'resources', 'app.asar');
    fs.mkdirSync(path.dirname(asarPath), { recursive: true });
    original = makeAsar('2.43.1');
    fs.writeFileSync(asarPath, original);
    baselineFile = path.join(sandbox, 'baseline.json');
    fs.writeFileSync(baselineFile, JSON.stringify({
      schema: 1,
      baselineId: 'full-test-2.43.1',
      appVersion: '2.43.1',
      supportedVersionPattern: '^2\\.43\\.1$',
      asar: { sha256: sha256Buffer(original) },
      anchors: ANCHORS,
    }));
  });

  after(() => {
    if (sandbox) fs.rmSync(sandbox, { recursive: true, force: true });
  });

  it('full 模式安装、幂等、卸载还原', async () => {
    const installed = await run(['install', '--mode', 'full']);
    assert.equal(installed.code, 0, installed.error);
    assert.equal(installed.json.status, 'patched');
    assert.equal(installed.json.manifest.mode, 'full');
    assert.deepEqual(installed.json.manifest.modifiedFiles, [
      'dist/agy-i18n-core.js', 'dist/agy-i18n-main-menu.js', 'dist/agy-i18n-main-shell.js',
      'dist/agy-i18n-main.js', 'dist/agy-i18n-translator.js', 'dist/computer/computerTray.js',
      'dist/computer/desktopTrayController.js', 'dist/main.js', 'dist/preload.js',
    ]);
    const patchedHash = sha256File(asarPath);
    assert.equal(patchedHash, installed.json.manifest.patchedSha256);
    const buf = fs.readFileSync(asarPath);
    const parsed = parseAsar(buf);
    const mainText = readEntry(buf, parsed, 'dist/main.js').toString('utf8');
    assert.ok(mainText.includes('require("./agy-i18n-main.js").install();'));
    assert.ok(mainText.includes('require("./agy-i18n-main.js").applyMenu();'));
    assert.ok(readEntry(buf, parsed, 'dist/agy-i18n-main.js').toString('utf8').includes('"未找到二进制文件"'));
    assert.equal((await run(['install', '--mode', 'full'])).json.status, 'already-patched');
    assert.equal(sha256File(asarPath), patchedHash);
    assert.equal((await run(['status'])).json.status, 'patched');
    assert.equal((await run(['diagnose'])).json.anchorsOk, true);
    const removed = await run(['uninstall']);
    assert.equal(removed.code, 0, removed.error);
    assert.equal(removed.json.status, 'restored');
    assert.equal(sha256File(asarPath), sha256Buffer(original));
  });

  it('full 模式不兼容版本与缺失锚点零写入拒绝（退出码 10）', async () => {
    const base = JSON.parse(fs.readFileSync(baselineFile, 'utf8'));
    const before = sha256File(asarPath);
    const wrongBaseline = path.join(sandbox, 'baseline-wrong.json');
    fs.writeFileSync(wrongBaseline, JSON.stringify({ ...base, supportedVersionPattern: '^9\\.9\\.9$' }));
    const wrongRes = await run(['install', '--mode', 'full'], wrongBaseline);
    assert.equal(wrongRes.code, 10, wrongRes.error);
    assert.equal(sha256File(asarPath), before);

    const oldBaseline = path.join(sandbox, 'baseline-old.json');
    fs.writeFileSync(oldBaseline, JSON.stringify({ ...base, anchors: { mainJsSetupCall: ANCHORS.mainJsSetupCall, preloadWebFrame: 'webFrame' } }));
    const anchorRes = await run(['install', '--mode', 'full'], oldBaseline);
    assert.equal(anchorRes.code, 10, anchorRes.error);
    assert.match(anchorRes.error, /壳层锚点/);
    assert.equal(sha256File(asarPath), before);
  });

  it('minimal 模式安装仍不改写 main.js，模式切换提示先卸载', async () => {
    const installed = await run(['install', '--mode', 'minimal']);
    assert.equal(installed.code, 0, installed.error);
    assert.equal(installed.json.manifest.mode, 'minimal');
    const buf = fs.readFileSync(asarPath);
    const parsed = parseAsar(buf);
    assert.equal(readEntry(buf, parsed, 'dist/main.js').toString('utf8'), MAIN_TEMPLATE);
    assert.equal(parsed.header.files.dist.files['agy-i18n-main.js'], undefined);
    const switchRes = await run(['install', '--mode', 'full']);
    assert.equal(switchRes.code, 1);
    assert.match(switchRes.error, /请先卸载后再以 --mode full 安装/);
    assert.equal(sha256File(asarPath), installed.json.manifest.patchedSha256);
    assert.equal((await run(['uninstall'])).json.status, 'restored');
  });
});
