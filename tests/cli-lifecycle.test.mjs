// tests/cli-lifecycle.test.mjs v1.0.1
// 补丁生命周期集成测试：全部在 .tmp/ 沙箱样本上执行，绝不触碰真实安装目录与用户数据。
// 对应 docs/testing.md T-PAT-01～T-PAT-05、T-PAT-06（cleanup-only）与不兼容拒绝。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { after, before, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { createAsarBuffer, parseAsar, readEntry } from '../patch/src/asar.mjs';
import { main } from '../patch/cli.mjs';
import { sha256Buffer, sha256File } from '../patch/src/hash.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
let sandbox;
let installDir;
let dataDir;
let asarPath;
let baselineFile;
let originalBuffer;
let baseline;
let patchedHash;

const noRunning = { assertAppNotRunning: () => [], listRunningAppProcesses: () => [] };

async function run(args) {
  const logs = [];
  const origLog = console.log;
  const origErr = console.error;
  console.log = (...parts) => logs.push(parts.join(' '));
  console.error = (...parts) => logs.push(parts.join(' '));
  try {
    const code = await main([...args, '--install-dir', installDir, '--data-dir', dataDir, '--baseline', baselineFile, '--json'], noRunning);
    return { code, json: code === 0 ? JSON.parse(logs.join('\n')) : null };
  } catch (err) {
    return { code: err.exitCode || 2, error: err.message };
  } finally {
    console.log = origLog;
    console.error = origErr;
  }
}

function makeAsar(version, extra = '') {
  return createAsarBuffer({
    'package.json': Buffer.from(JSON.stringify({ name: 'antigravity', version })),
    'dist/preload.js': Buffer.from(`const { webFrame } = require("electron");\n${extra}`),
    'dist/main.js': Buffer.from('function setupApplicationMenu(url) {}\n'),
  });
}

describe('补丁生命周期（沙箱）', () => {
  before(() => {
    fs.mkdirSync(path.join(ROOT, '.tmp'), { recursive: true });
    sandbox = fs.mkdtempSync(path.join(ROOT, '.tmp', 'cli-lifecycle-'));
    installDir = path.join(sandbox, 'install');
    dataDir = path.join(sandbox, 'data');
    asarPath = path.join(installDir, 'resources', 'app.asar');
    fs.mkdirSync(path.dirname(asarPath), { recursive: true });
    originalBuffer = makeAsar('2.43.1');
    fs.writeFileSync(asarPath, originalBuffer);
    baseline = {
      schema: 1,
      baselineId: 'test-2.43.1',
      appVersion: '2.43.1',
      supportedVersionPattern: '^2\\.43\\.1$',
      asar: { sha256: sha256Buffer(originalBuffer) },
      anchors: { mainJsSetupCall: 'setupApplicationMenu(' },
    };
    baselineFile = path.join(sandbox, 'baseline.json');
    fs.writeFileSync(baselineFile, JSON.stringify(baseline));
  });

  after(() => {
    if (sandbox) fs.rmSync(sandbox, { recursive: true, force: true });
  });

  it('安装写入补丁、备份与清单，且运行时标记全部展开', async () => {
    const res = await run(['install']);
    assert.equal(res.code, 0, res.error);
    assert.equal(res.json.status, 'patched');
    assert.equal(res.json.manifest.originalSha256, sha256Buffer(originalBuffer));
    patchedHash = sha256File(asarPath);
    assert.equal(patchedHash, res.json.manifest.patchedSha256);
    const buf = fs.readFileSync(asarPath);
    const parsed = parseAsar(buf);
    assert.match(readEntry(buf, parsed, 'dist/preload.js').toString('utf8'), /agcn: L1\/L3 注入装载/);
    const core = readEntry(buf, parsed, 'dist/agy-i18n-core.js').toString('utf8');
    assert.ok(core.includes('["System Settings","系统设置"]'));
    assert.match(core, /enable-i18n/);
    assert.doesNotMatch(core, /\/\*__AGCN_/);
    assert.ok(readEntry(buf, parsed, 'dist/agy-i18n-translator.js').length > 0);
    assert.equal(sha256File(path.join(dataDir, 'backup', 'app.asar')), sha256Buffer(originalBuffer));
  });

  it('重复安装返回 already-patched 且零写入', async () => {
    const res = await run(['install']);
    assert.equal(res.code, 0, res.error);
    assert.equal(res.json.status, 'already-patched');
    assert.equal(sha256File(asarPath), patchedHash);
  });

  it('status 与 diagnose 只读返回真实状态', async () => {
    assert.equal((await run(['status'])).json.status, 'patched');
    const diag = (await run(['diagnose'])).json;
    assert.equal(diag.baselineExists, true);
    assert.equal(diag.detectedVersion, '2.43.1');
  });

  it('卸载还原后哈希与原版逐字节一致，再次卸载返回未安装', async () => {
    const res = await run(['uninstall']);
    assert.equal(res.code, 0, res.error);
    assert.equal(res.json.status, 'restored');
    assert.equal(sha256File(asarPath), sha256Buffer(originalBuffer));
    assert.equal(fs.existsSync(path.join(dataDir, 'manifest.json')), false);
    assert.equal((await run(['uninstall'])).code, 14);
  });

  it('应用更新替换后卸载仅清理过期清单与备份，不覆盖新版文件', async () => {
    await run(['install']);
    const updated = makeAsar('2.43.2', '// updated\n');
    fs.writeFileSync(asarPath, updated);
    const res = await run(['uninstall']);
    assert.equal(res.code, 0, res.error);
    assert.equal(res.json.status, 'cleanup-only');
    assert.equal(sha256File(asarPath), sha256Buffer(updated));
  });

  it('不兼容版本零写入拒绝（退出码 10）', async () => {
    const wrong = path.join(sandbox, 'baseline-wrong.json');
    fs.writeFileSync(wrong, JSON.stringify({ ...baseline, supportedVersionPattern: '^9\\.9\\.9$' }));
    const before = sha256File(asarPath);
    const logs = [];
    const origLog = console.log;
    const origErr = console.error;
    console.log = (...parts) => logs.push(parts.join(' '));
    console.error = (...parts) => logs.push(parts.join(' '));
    let code;
    try {
      await main(['install', '--install-dir', installDir, '--data-dir', dataDir, '--baseline', wrong, '--json'], noRunning);
      code = 0;
    } catch (err) {
      code = err.exitCode || 2;
    } finally {
      console.log = origLog;
      console.error = origErr;
    }
    assert.equal(code, 10);
    assert.equal(sha256File(asarPath), before);
  });
});
