// tests/cli-hardening.test.mjs v1.0.0
// CLI 加固集成测试：卸载状态区分、清单 JSON 损坏降级、--json 错误输出格式。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { after, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { atomicWriteFile } from '../patch/src/atomic.mjs';
import { createAsarBuffer } from '../patch/src/asar.mjs';
import { verifyFailed } from '../patch/src/errors.mjs';
import { sha256Buffer, sha256File } from '../patch/src/hash.mjs';
import { main, formatCliError } from '../patch/cli.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const noRunning = { assertAppNotRunning: () => [], listRunningAppProcesses: () => [] };
const sandboxes = [];

fs.mkdirSync(path.join(ROOT, '.tmp'), { recursive: true });

function createSandbox(prefix) {
  const sandbox = fs.mkdtempSync(path.join(ROOT, '.tmp', prefix));
  sandboxes.push(sandbox);
  const installDir = path.join(sandbox, 'install');
  const dataDir = path.join(sandbox, 'data');
  const asarPath = path.join(installDir, 'resources', 'app.asar');
  fs.mkdirSync(path.dirname(asarPath), { recursive: true });
  const original = createAsarBuffer({
    'package.json': Buffer.from(JSON.stringify({ name: 'antigravity', version: '2.43.1' })),
    'dist/preload.js': Buffer.from('const { webFrame } = require("electron");\n'),
    'dist/main.js': Buffer.from('function setupApplicationMenu(url) {}\n'),
  });
  fs.writeFileSync(asarPath, original);
  const baselineFile = path.join(sandbox, 'baseline.json');
  fs.writeFileSync(baselineFile, JSON.stringify({
    schema: 1,
    baselineId: 'hardening-test-2.43.1',
    appVersion: '2.43.1',
    supportedVersionPattern: '^2\\.43\\.1$',
    asar: { sha256: sha256Buffer(original) },
    anchors: { mainJsSetupCall: 'setupApplicationMenu(' },
  }));
  return { sandbox, installDir, dataDir, asarPath, baselineFile, original };
}

async function invoke(args, sb, deps = {}) {
  const logs = [];
  const origLog = console.log;
  const origErr = console.error;
  console.log = (...parts) => logs.push(parts.join(' '));
  console.error = (...parts) => logs.push(parts.join(' '));
  try {
    const code = await main([
      ...args,
      '--install-dir', sb.installDir,
      '--data-dir', sb.dataDir,
      '--baseline', sb.baselineFile,
      '--json',
    ], { ...noRunning, ...deps });
    return { code, json: code === 0 ? JSON.parse(logs.join('\n')) : null };
  } catch (err) {
    return { code: err.exitCode || 2, error: err.message };
  } finally {
    console.log = origLog;
    console.error = origErr;
  }
}

function backupPath(sb) {
  return path.join(sb.dataDir, 'backup', 'app.asar');
}

after(() => {
  for (const dir of sandboxes) fs.rmSync(dir, { recursive: true, force: true });
});

describe('卸载状态区分', () => {
  it('asar 已是原版哈希时按 already-original 清理清单与备份', async () => {
    const sb = createSandbox('hardening-original-');
    assert.equal((await invoke(['install'], sb)).code, 0);
    atomicWriteFile(sb.asarPath, sb.original);
    const res = await invoke(['uninstall'], sb);
    assert.equal(res.code, 0, res.error);
    assert.equal(res.json.status, 'cleanup-only');
    assert.equal(res.json.reason, 'already-original');
    assert.equal(fs.existsSync(path.join(sb.dataDir, 'manifest.json')), false);
    assert.equal(fs.existsSync(backupPath(sb)), false);
    assert.equal(sha256File(sb.asarPath), sha256Buffer(sb.original));
  });

  it('同版本但哈希被改动时拒绝卸载并保留备份与清单', async () => {
    const sb = createSandbox('hardening-unknown-');
    assert.equal((await invoke(['install'], sb)).code, 0);
    const tampered = Buffer.concat([fs.readFileSync(sb.asarPath), Buffer.from('tamper')]);
    fs.writeFileSync(sb.asarPath, tampered);
    const res = await invoke(['uninstall'], sb);
    assert.equal(res.code, 12);
    assert.match(res.error, /无法判定来源/);
    assert.equal(fs.existsSync(path.join(sb.dataDir, 'manifest.json')), true);
    assert.equal(fs.existsSync(backupPath(sb)), true);
    assert.equal(sha256File(sb.asarPath), sha256Buffer(tampered));
  });
});

describe('清单 JSON 损坏降级', () => {
  it('status/diagnose 报告 manifest-invalid 而不崩溃', async () => {
    const sb = createSandbox('hardening-manifest-');
    assert.equal((await invoke(['install'], sb)).code, 0);
    const manifestFile = path.join(sb.dataDir, 'manifest.json');
    fs.writeFileSync(manifestFile, '{broken json');
    const status = await invoke(['status'], sb);
    assert.equal(status.code, 0, status.error);
    assert.equal(status.json.status, 'manifest-invalid');
    assert.equal(status.json.manifestError, '补丁清单不是有效 JSON 或结构无效');
    const diag = await invoke(['diagnose'], sb);
    assert.equal(diag.code, 0, diag.error);
    assert.equal(diag.json.status.status, 'manifest-invalid');
  });

  it('损坏清单下 uninstall 拒绝并保留现场，基线 asar 上 install 可重建清单', async () => {
    const sb = createSandbox('hardening-manifest-ops-');
    assert.equal((await invoke(['install'], sb)).code, 0);
    const manifestFile = path.join(sb.dataDir, 'manifest.json');
    fs.writeFileSync(manifestFile, '{"schema":1');
    const refused = await invoke(['uninstall'], sb);
    assert.equal(refused.code, 12);
    assert.match(refused.error, /补丁清单损坏，无法安全卸载/);
    assert.equal(fs.existsSync(backupPath(sb)), true);
    // 恢复原版 asar 后，install 将损坏清单视为未安装并重建
    atomicWriteFile(sb.asarPath, sb.original);
    const reinstalled = await invoke(['install'], sb);
    assert.equal(reinstalled.code, 0, reinstalled.error);
    assert.equal(reinstalled.json.status, 'patched');
    assert.equal(JSON.parse(fs.readFileSync(manifestFile, 'utf8')).schema, 1);
  });
});

describe('--json 错误输出', () => {
  it('formatCliError 输出稳定 JSON 结构并区分退出码', () => {
    const err = verifyFailed('boom');
    const parsed = JSON.parse(formatCliError(err, { json: true }));
    assert.equal(parsed.error.exitCode, 12);
    assert.equal(parsed.error.message, 'boom');
    assert.equal(formatCliError(err, { json: false }), '错误：boom');
    const internal = JSON.parse(formatCliError(new Error('boom'), { json: true }));
    assert.equal(internal.error.exitCode, 2);
    assert.match(internal.error.message, /内部错误：boom/);
  });

  it('CLI 子进程在 --json 下把错误以 JSON 写到 stderr', () => {
    const sb = createSandbox('hardening-json-');
    const res = spawnSync(process.execPath, [
      path.join(ROOT, 'patch', 'cli.mjs'), 'uninstall',
      '--install-dir', sb.installDir, '--data-dir', sb.dataDir,
      '--baseline', sb.baselineFile, '--json',
    ], { encoding: 'utf8' });
    assert.equal(res.status, 14);
    const parsed = JSON.parse(res.stderr);
    assert.equal(parsed.error.exitCode, 14);
    assert.match(parsed.error.message, /未检测到补丁清单/);
    assert.equal(res.stdout, '');
  });
});
