// tests/runtime-contract.test.mjs v1.0.1
// 运行时注入脚本的构建标记与拼接语法契约测试。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import { describe, it } from 'node:test';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const RUNTIME = path.join(ROOT, 'patch', 'runtime');
const read = (name) => fs.readFileSync(path.join(RUNTIME, name), 'utf8');

describe('运行时注入构建契约', () => {
  it('renderer.js 仅作为入口模板保留两处内联标记', () => {
    const entry = read('renderer.js');
    assert.equal((entry.match(/\/\*__AGCN_RENDERER_FLAGS__\*\//g) || []).length, 1);
    assert.equal((entry.match(/\/\*__AGCN_RENDERER_DOM__\*\//g) || []).length, 1);
    assert.ok(entry.split('\n').length <= 20);
  });

  it('renderer-dom.js 保留词典与 DOM 开关标记', () => {
    const dom = read('renderer-dom.js');
    assert.match(dom, /\/\*__AGCN_RENDERER_DICT__\*\//);
    assert.match(dom, /\/\*__AGCN_ENABLE_DOM__\*\//);
  });

  it('agy-i18n-core.js 保留三处构建标记', () => {
    const core = read('agy-i18n-core.js');
    assert.match(core, /\/\*__AGCN_MAIN_DICT__\*\//);
    assert.match(core, /\/\*__AGCN_RENDERER_DICT__\*\//);
    assert.match(core, /\/\*__AGCN_RENDERER_SCRIPT__\*\//);
  });

  it('两段子脚本拼接后语法合法', () => {
    const merged = `${read('renderer-flags.js').trim()}\n${read('renderer-dom.js').trim()}\n`;
    assert.doesNotThrow(() => new vm.Script(merged));
  });
});
