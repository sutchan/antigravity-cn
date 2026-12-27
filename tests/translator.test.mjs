// tests/translator.test.mjs v1.0.3
// 主进程翻译核心纯函数单测（对应 docs/testing.md T-MENU/T-DOM 静态部分）。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import { describe, it } from 'node:test';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { buildTranslatorScript } from '../patch/src/inject-build.mjs';

// 注入脚本面向 Electron 的 CommonJS 上下文，使用独立 vm 沙箱加载构建后的自包含单文件。
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const source = buildTranslatorScript({ runtimeDir: path.join(ROOT, 'patch/runtime') });

function loadTranslator(env = {}) {
  const sandbox = { module: { exports: {} }, TextEncoder, TextDecoder, ...env };
  sandbox.exports = sandbox.module.exports;
  vm.runInNewContext(source, sandbox, { filename: 'dist/agy-i18n-translator.js' });
  return sandbox.module.exports;
}

const { createTranslator, translateHtml, translateDataUrl } = loadTranslator();

const translator = createTranslator([
  ['Provide Feedback', '提供反馈'],
  ['Code Search', '代码搜索'],
  ['Saved {count} files', '已保存 {count} 个文件'],
  ['Running', '运行中'],
]);

describe('createTranslator', () => {
  it('精确匹配并保留首尾空白', () => {
    assert.equal(translator.translateText('  Provide Feedback  '), '  提供反馈  ');
    assert.equal(translator.translateText('Provide Feedback'), '提供反馈');
  });

  it('占位符模板替换且保留占位符值', () => {
    assert.equal(translator.translateText('Saved 12 files'), '已保存 12 个文件');
  });

  it('非字符串、超长与非 ASCII 文本原样返回', () => {
    assert.equal(translator.translateText(null), null);
    assert.equal(translator.translateText('a'.repeat(4001)), 'a'.repeat(4001));
    assert.equal(translator.translateText('中文内容'), '中文内容');
    assert.equal(translator.translateText('Unknown English'), 'Unknown English');
  });

  it('托盘提示括号格式单独处理', () => {
    assert.equal(translator.translateTooltip('Running (Provide Feedback)'), '运行中（提供反馈）');
  });

  it('单词字面量模板不误吞普通英文短语', () => {
    const openOnly = createTranslator([['Open {appName}', '打开 {appName}']]);
    assert.equal(openOnly.translateText('Open Antigravity'), '打开 Antigravity');
    assert.equal(openOnly.translateText('Open in Code Search'), 'Open in Code Search');
    assert.equal(openOnly.translateText('Open settings'), 'Open settings');
    const withExact = createTranslator([
      ['Open {appName}', '打开 {appName}'],
      ['Open in Code Search', '在代码搜索中打开'],
    ]);
    assert.equal(withExact.translateText('Open in Code Search'), '在代码搜索中打开');
  });
});

describe('HTML 与 data URL 翻译', () => {
  it('设置 html lang 并翻译文本与属性，跳过 style 块', () => {
    const html = '<html><style>Provide Feedback</style><body><p title="Code Search">Provide Feedback</p></body></html>';
    const out = translateHtml(html, translator);
    assert.match(out, /<html lang="zh-CN">/);
    assert.match(out, /<style>Provide Feedback<\/style>/);
    assert.match(out, /title="代码搜索"/);
    assert.match(out, />提供反馈</);
  });

  it('转义文本与属性中的特殊字符', () => {
    const custom = createTranslator([['Use <name> & "save"', '使用 <name> 与 "保存"']]);
    const out = translateHtml('<p title="Use &lt;name&gt; &amp; &quot;save&quot;">x</p>', custom);
    assert.match(out, /title="使用 &lt;name&gt; 与 &quot;保存&quot;"/);
  });

  it('仅处理 data:text/html，其余 URL 原样返回', () => {
    assert.equal(translateDataUrl('https://example.com', translator), 'https://example.com');
    const url = 'data:text/html,' + encodeURIComponent('<html><body>Provide Feedback</body></html>');
    const out = translateDataUrl(url, translator);
    assert.notEqual(out, url);
    assert.match(decodeURIComponent(out), /提供反馈/);
  });

  it('base64 data URL 翻译后仍为合法 base64 且中文可还原（无 Buffer 环境同样成立）', () => {
    const html = '<html><head><meta charset="utf-8"></head><body><p>Provide Feedback</p></body></html>';
    const url = 'data:text/html;charset=utf-8;base64,' + Buffer.from(html, 'utf8').toString('base64');
    for (const env of [{}, { Buffer }]) {
      const impl = loadTranslator(env);
      const out = impl.translateDataUrl(url, translator);
      assert.notEqual(out, url);
      assert.match(out, /^data:text\/html;charset=utf-8;base64,/);
      const body = out.slice(out.indexOf(',') + 1);
      const decoded = Buffer.from(body, 'base64').toString('utf8');
      assert.match(decoded, /提供反馈/);
      assert.match(decoded, /<meta charset="utf-8">/);
    }
    assert.equal(
      translateDataUrl('data:text/html;base64,!!!not-base64!!!', translator),
      'data:text/html;base64,!!!not-base64!!!',
    );
  });
});
