// tests/cli-rollback.test.mjs v1.0.0
// 安装回滚与配置键保护集成测试（T-PAT-08/09）：注入原子写入故障验证自动回滚，确认不触碰用户配置。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { after, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { atomicWriteFile } from '../patch/src/atomic.mjs';
import { createAsarBuffer } from '../patch/src/asar.mjs';
import { sha256Buffer, sha256File } from '../patch/src/hash.mjs';
import { main } from '../patch/cli.mjs';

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
    baselineId: 'rollback-test-2.43.1',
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

function leftoverTempFiles(sb) {
  const backupDir = path.join(sb.dataDir, 'backup');
  const names = fs.readdirSync(path.join(sb.installDir, 'resources'));
  if (fs.existsSync(backupDir)) names.push(...fs.readdirSync(backupDir));
  return names.filter((name) => name.includes('agcn-tmp'));
}

after(() => {
  for (const dir of sandboxes) fs.rmSync(dir, { recursive: true, force: true });
});

describe('安装回滚与配置键保护（沙箱）', () => {
  it('补丁后哈希校验失败时自动回滚到原版并清理备份/清单（T-PAT-08）', async () => {
    const sb = createSandbox('cli-rollback-patch-');
    const originalHash = sha256File(sb.asarPath);
    let corrupted = false;
    const res = await invoke(['install'], sb, {
      atomicWriteFile(target, data) {
        // 首次写 app.asar 时模拟落盘损坏，触发哈希校验失败与回滚
        if (!corrupted && target === sb.asarPath) {
          corrupted = true;
          return atomicWriteFile(target, Buffer.from('corrupted-patch'));
        }
        return atomicWriteFile(target, data);
      },
    });
    assert.equal(res.code, 12);
    assert.match(res.error, /补丁后哈希校验失败/);
    assert.equal(sha256File(sb.asarPath), originalHash);
    assert.equal(fs.existsSync(path.join(sb.dataDir, 'backup', 'app.asar')), false);
    assert.equal(fs.existsSync(path.join(sb.dataDir, 'manifest.json')), false);
    assert.deepEqual(leftoverTempFiles(sb), []);
    const ok = await invoke(['install'], sb);
    assert.equal(ok.code, 0, ok.error);
    assert.equal(ok.json.status, 'patched');
    const removed = await invoke(['uninstall'], sb);
    assert.equal(removed.code, 0, removed.error);
    assert.equal(sha256File(sb.asarPath), originalHash);
  });

  it('备份哈希不符时拒绝继续并回滚，不留下半补丁文件（T-PAT-08）', async () => {
    const sb = createSandbox('cli-rollback-backup-');
    const originalHash = sha256File(sb.asarPath);
    const backupFile = path.join(sb.dataDir, 'backup', 'app.asar');
    let corrupted = false;
    const res = await invoke(['install'], sb, {
      atomicWriteFile(target, data) {
        // 首次写备份时模拟内容损坏，触发备份哈希不一致
        if (!corrupted && target === backupFile) {
          corrupted = true;
          return atomicWriteFile(target, Buffer.from('corrupted-backup'));
        }
        return atomicWriteFile(target, data);
      },
    });
    assert.equal(res.code, 12);
    assert.match(res.error, /备份哈希与清单不一致|备份哈希校验失败/);
    assert.equal(sha256File(sb.asarPath), originalHash);
    assert.equal(fs.existsSync(backupFile), false);
    assert.equal(fs.existsSync(path.join(sb.dataDir, 'manifest.json')), false);
    assert.deepEqual(leftoverTempFiles(sb), []);
  });

  it('安装/卸载不修改 app_storage.json 用户配置键，清单记录 configKeysChanged 为空（T-PAT-09）', async () => {
    const sb = createSandbox('cli-config-');
    const appDataDir = path.join(sb.sandbox, 'AppData');
    const storagePath = path.join(appDataDir, 'Antigravity', 'app_storage.json');
    fs.mkdirSync(path.dirname(storagePath), { recursive: true });
    const sentinel = Buffer.from('{\n  "agy.locale": "en",\n  "custom.keep": true\n}\n');
    fs.writeFileSync(storagePath, sentinel);
    const prevAppData = process.env.APPDATA;
    process.env.APPDATA = appDataDir;
    try {
      const installed = await invoke(['install'], sb);
      assert.equal(installed.code, 0, installed.error);
      assert.deepEqual(installed.json.manifest.configKeysChanged, []);
      assert.equal(sha256File(storagePath), sha256Buffer(sentinel));
      const removed = await invoke(['uninstall'], sb);
      assert.equal(removed.code, 0, removed.error);
      assert.equal(sha256File(storagePath), sha256Buffer(sentinel));
    } finally {
      if (prevAppData === undefined) delete process.env.APPDATA;
      else process.env.APPDATA = prevAppData;
    }
  });
});
