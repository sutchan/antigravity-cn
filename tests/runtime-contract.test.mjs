// tests/runtime-contract.test.mjs v1.0.3
// 运行时注入脚本的构建标记与拼接语法契约测试。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import { describe, it } from 'node:test';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { buildCoreScript, buildPreloadSnippet, buildRendererScript, buildTranslatorScript } from '../patch/src/inject-build.mjs';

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

  it('translator.js 保留 HTML 内联标记，展开后语法合法且无占位残留', () => {
    assert.equal((read('translator.js').match(/\/\*__AGCN_TRANSLATOR_HTML__\*\//g) || []).length, 1);
    const script = buildTranslatorScript({ runtimeDir: RUNTIME });
    assert.doesNotMatch(script, /\/\*__AGCN_/);
    assert.doesNotThrow(() => new vm.Script(script));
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

  it('标记与占位字面量成对，展开后的主世界脚本与 core 脚本语法合法', () => {
    assert.match(read('renderer-dom.js'), /\/\*__AGCN_RENDERER_DICT__\*\/\{\}/);
    assert.match(read('renderer-dom.js'), /\/\*__AGCN_ENABLE_DOM__\*\/true/);
    const coreTpl = read('agy-i18n-core.js');
    assert.match(coreTpl, /\/\*__AGCN_MAIN_DICT__\*\/\[\]/);
    assert.match(coreTpl, /\/\*__AGCN_RENDERER_DICT__\*\/\[\]/);
    assert.match(coreTpl, /\/\*__AGCN_RENDERER_SCRIPT__\*\/""/);
    const localesDir = path.join(ROOT, 'locales', 'zh-CN');
    const rendererScript = buildRendererScript({ runtimeDir: RUNTIME, localesDir });
    assert.doesNotThrow(() => new vm.Script(rendererScript));
    const core = buildCoreScript({ runtimeDir: RUNTIME, localesDir, rendererScript });
    assert.doesNotThrow(() => new vm.Script(core));
  });

  it('preload 装载片段内联主世界脚本且不依赖相对 require（sandbox preload 兼容）', () => {
    const localesDir = path.join(ROOT, 'locales', 'zh-CN');
    const rendererScript = buildRendererScript({ runtimeDir: RUNTIME, localesDir });
    const snippet = buildPreloadSnippet(rendererScript);
    assert.doesNotMatch(snippet, /require\(\s*["']\.\//);
    let captured = null;
    const sandbox = {
      require: (name) => {
        assert.equal(name, 'electron');
        return { webFrame: { executeJavaScript: (code) => { captured = code; return Promise.resolve(); } } };
      },
    };
    assert.doesNotThrow(() => vm.runInNewContext(snippet, sandbox));
    assert.equal(captured, rendererScript);
    assert.doesNotThrow(() => new vm.Script(captured));
  });
});
