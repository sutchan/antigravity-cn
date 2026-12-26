// tests/main-literals.test.mjs v1.0.0
// full 模式主进程定点字面量本地化测试：缺失/重复/目标文件缺失时拒绝写入（不产生半补丁）。

import assert from 'node:assert/strict';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { parseAsar } from '../patch/src/asar.mjs';
import { buildPatchedAsar } from '../patch/src/inject-build.mjs';
import { ANCHORS, MAIN_TEMPLATE, makeAsar } from './helpers/asar-fixture.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const RUNTIME = path.join(ROOT, 'patch', 'runtime');
const LOCALES = path.join(ROOT, 'locales', 'zh-CN');

const buildFull = (buffer) => buildPatchedAsar({
  asarBuffer: buffer,
  parsed: parseAsar(buffer),
  runtimeDir: RUNTIME,
  localesDir: LOCALES,
  mode: 'full',
  anchors: ANCHORS,
});

describe('full 模式主进程字面量本地化校验', () => {
  it('目标字面量缺失时拒绝构建', () => {
    const broken = makeAsar('2.43.1', MAIN_TEMPLATE, {
      'dist/computer/computerTray.js': Buffer.from('"use strict";\nmodule.exports = {};\n'),
    });
    assert.throws(() => buildFull(broken), /主进程字面量缺失或重复/);
  });

  it('目标字面量重复时拒绝构建', () => {
    const dup = makeAsar('2.43.1', MAIN_TEMPLATE, {
      'dist/computer/computerTray.js': Buffer.from("'An agent needs your confirmation';'An agent needs your confirmation';'An agent needs your permission';"),
    });
    assert.throws(() => buildFull(dup), /主进程字面量缺失或重复/);
  });

  it('目标文件缺失时拒绝构建', () => {
    const buffer = makeAsar('2.43.1', MAIN_TEMPLATE);
    const parsed = parseAsar(buffer);
    const computer = parsed.header.files.dist.files.computer.files;
    delete computer['computerTray.js'];
    assert.throws(
      () => buildPatchedAsar({ asarBuffer: buffer, parsed, runtimeDir: RUNTIME, localesDir: LOCALES, mode: 'full', anchors: ANCHORS }),
      /主进程字面量目标文件缺失/,
    );
  });
});
