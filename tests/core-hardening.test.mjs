// tests/core-hardening.test.mjs v1.0.0
// 中低危加固单元测试：asar 边界校验复用、原子写入临时名/目录 fsync、日志路径与凭据脱敏。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { after, describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { patchAsarBuffer, parseAsar, readEntry, createAsarBuffer } from '../patch/src/asar.mjs';
import { atomicWriteFile } from '../patch/src/atomic.mjs';
import { createLogger } from '../patch/src/logger.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const sandboxes = [];

fs.mkdirSync(path.join(ROOT, '.tmp'), { recursive: true });

function makeAsar() {
  return createAsarBuffer({
    'package.json': Buffer.from(JSON.stringify({ name: 'antigravity', version: '2.43.1' })),
    'dist/preload.js': Buffer.from('const { webFrame } = require("electron");\n'),
    'dist/main.js': Buffer.from('function setupApplicationMenu(url) {}\n'),
  });
}

after(() => {
  for (const dir of sandboxes) fs.rmSync(dir, { recursive: true, force: true });
});

describe('asar 边界校验复用', () => {
  it('readEntry 对越界 size/offset 抛出偏移越界错误', () => {
    const buf = makeAsar();
    const parsed = parseAsar(buf);
    parsed.header.files.dist.files['preload.js'].size = 1024 * 1024;
    assert.throws(() => readEntry(buf, parsed, 'dist/preload.js'), /条目偏移越界/);
    const negative = parseAsar(buf);
    negative.header.files.dist.files['main.js'].offset = -16;
    assert.throws(() => readEntry(buf, negative, 'dist/main.js'), /条目偏移越界/);
  });

  it('patchAsarBuffer 读取未替换的原条目时同样拒绝越界偏移', () => {
    const buf = makeAsar();
    const parsed = parseAsar(buf);
    parsed.header.files.dist.files['main.js'].offset = '999999';
    assert.throws(
      () => patchAsarBuffer(buf, parsed, { replace: { 'dist/preload.js': Buffer.from('// replaced\n') } }),
      /条目偏移越界/,
    );
  });
});

describe('原子写入加固', () => {
  it('临时名使用密码学随机数并独占创建、重命名后 fsync 父目录', () => {
    const source = fs.readFileSync(path.join(ROOT, 'patch/src/atomic.mjs'), 'utf8');
    assert.doesNotMatch(source, /Math\.random/);
    assert.match(source, /randomBytes\(8\)/);
    assert.match(source, /openSync\(tmpPath, "wx"/);
    assert.match(source, /fsyncDir\(dir\)/);
  });

  it('连续覆盖写入保持目标内容正确且不残留临时文件', () => {
    const dir = fs.mkdtempSync(path.join(ROOT, '.tmp', 'core-atomic-'));
    sandboxes.push(dir);
    const target = path.join(dir, 'nested', 'data.bin');
    atomicWriteFile(target, Buffer.from('first'));
    atomicWriteFile(target, Buffer.from('second'));
    assert.equal(fs.readFileSync(target, 'utf8'), 'second');
    const leftovers = fs.readdirSync(path.dirname(target)).filter((name) => name.includes('agcn-tmp'));
    assert.deepEqual(leftovers, []);
  });
});

describe('日志脱敏加固', () => {
  it('屏蔽用户目录、Bearer 凭据与 URL token 参数', () => {
    const lines = [];
    const logger = createLogger(null, { sink: (line) => lines.push(line) });
    const winHome = 'C:\\Users\\Alice\\AppData\\Antigravity\\app_storage.json';
    const nixHome = '/home/bob/.config/agy/settings.json';
    logger.warn('install', `读取 ${winHome} 与 ${nixHome} 失败`, {
      path: winHome,
      auth: 'Authorization: Bearer secret-abc.def',
      url: 'https://example.com/api?token=qwerty&x=1',
    });
    const line = lines.join('\n');
    assert.doesNotMatch(line, /Alice|bob/);
    assert.match(line, /C:\\Users\\%USER%\\AppData/);
    assert.match(line, /\/home\/%USER%\/\.config/);
    assert.doesNotMatch(line, /secret-abc\.def/);
    assert.match(line, /Bearer \[redacted\]/);
    assert.match(line, /token=\[redacted\]&x=1/);
  });
});
