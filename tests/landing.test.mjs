// tests/landing.test.mjs v1.0.6
// Vercel 落地页静态资源与配置检查：确保可零构建部署、版本一致且无外部资源依赖。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), 'utf8');

describe('Vercel 落地页', () => {
  it('vercel.json 指向 landing 静态目录并启用清理 URL', () => {
    const config = JSON.parse(read('vercel.json'));
    assert.equal(config.outputDirectory, 'landing');
    assert.equal(config.cleanUrls, true);
    assert.equal(config.trailingSlash, false);
    assert.ok(Array.isArray(config.headers) && config.headers.length > 0);
  });

  it('入口页面包含完整语义结构、版本口径与关键命令', () => {
    const html = read('landing/index.html');
    const version = read('VERSION').trim();
    assert.match(html, /^<!doctype html>/i);
    assert.match(html, /<html lang="zh-CN">/);
    assert.match(html, /<main id="main">/);
    assert.match(html, /<footer class="site-footer"/);
    assert.ok(html.includes(`v${version}`), `落地页版本未同步 ${version}`);
    assert.ok(html.includes('node patch/cli.mjs install --mode full'));
    assert.ok(html.includes('node patch/cli.mjs diagnose'));
    assert.ok(html.includes('node patch/cli.mjs uninstall'));
    assert.ok(html.includes('非官方'));
    assert.ok(html.includes('https://github.com/sutchan/antigravity-cn'));
    for (const asset of ['./styles.css', './app.js']) {
      assert.ok(html.includes(asset), `入口页面缺少资源引用：${asset}`);
      assert.ok(fs.existsSync(path.join(ROOT, 'landing', asset.slice(2))), `缺少静态资源：${asset}`);
    }
  });

  it('静态资源无外部脚本/字体/CDN 依赖且 JS 语法有效', () => {
    const html = read('landing/index.html');
    const css = read('landing/styles.css');
    const js = read('landing/app.js');
    const urls = (html + css + js).match(/https?:\/\/[^\s"'<>]+/g) || [];
    assert.ok(urls.every((url) => url.startsWith('https://github.com/sutchan/antigravity-cn')), `存在非 GitHub 外链：${urls.join(', ')}`);
    assert.ok(!/<script[^>]+src=["']https?:/i.test(html), '不应加载外部脚本');
    const check = spawnSync(process.execPath, ['--check', path.join(ROOT, 'landing/app.js')], { encoding: 'utf8' });
    assert.equal(check.status, 0, check.stderr);
  });
});
