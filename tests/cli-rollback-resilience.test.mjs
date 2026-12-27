// tests/cli-rollback-resilience.test.mjs v1.0.0
// 回滚步骤容错测试：单步回滚失败不阻断后续步骤，其余现场仍被恢复并记录失败明细。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { after, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { atomicWriteFile, removeFileIfExists } from '../patch/src/atomic.mjs';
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
    baselineId: 'resilience-test-2.43.1',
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

after(() => {
  for (const dir of sandboxes) fs.rmSync(dir, { recursive: true, force: true });
});

describe('回滚步骤容错', () => {
  it('备份清理失败时仍继续还原 asar 并记录失败步骤', async () => {
    const sb = createSandbox('cli-resilience-');
    const originalHash = sha256File(sb.asarPath);
    const backupFile = path.join(sb.dataDir, 'backup', 'app.asar');
    let corrupted = false;
    const res = await invoke(['install'], sb, {
      atomicWriteFile(target, data) {
        if (!corrupted && target === sb.asarPath) {
          corrupted = true;
          return atomicWriteFile(target, Buffer.from('corrupted-patch'));
        }
        return atomicWriteFile(target, data);
      },
      removeFileIfExists(target) {
        // 模拟回滚第一步（清理本次新建的备份）失败，后续 asar 还原不应被阻断
        if (target === backupFile) throw new Error('simulated backup cleanup failure');
        return removeFileIfExists(target);
      },
    });
    assert.equal(res.code, 12);
    assert.match(res.error, /补丁后哈希校验失败/);
    assert.equal(sha256File(sb.asarPath), originalHash);
    assert.equal(fs.existsSync(path.join(sb.dataDir, 'manifest.json')), false);
    const logText = fs.readFileSync(path.join(sb.dataDir, 'logs', 'patch.log'), 'utf8');
    assert.match(logText, /回滚步骤失败：backup/);
    assert.match(logText, /simulated backup cleanup failure/);
  });
});
