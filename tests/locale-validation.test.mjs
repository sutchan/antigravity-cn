// tests/locale-validation.test.mjs v1.0.1
// 词库静态校验脚本的端到端与核心校验函数单测（对应 docs/testing.md T-LOC 系列）。

import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { describe, it } from 'node:test';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { checkDictionary, checkGlossary } from '../scripts/locale-checks.mjs';
import { checkWhitelist } from '../scripts/whitelist-checks.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

const makeHeader = (extra = {}) => ({
  schemaVersion: 1,
  locale: 'zh-CN',
  description: '测试词库',
  updatedAt: '2026-12-26',
  ...extra,
});

const makeEntry = (extra = {}) => ({
  key: 'menu.newWindow',
  en: 'New Window',
  zh: '新建窗口',
  module: 'menu',
  location: 'menu-bar',
  note: '',
  status: 'reviewed',
  ...extra,
});

describe('词库校验脚本 CLI', () => {
  it('通过当前词库并输出四项统计', () => {
    const out = execFileSync(process.execPath, ['scripts/validate-locales.mjs'], {
      cwd: ROOT,
      encoding: 'utf8',
    });
    assert.match(out, /本地化词库校验通过/);
    assert.match(out, /renderer-extra: 197 条/);
    assert.match(out, /main: 270 条/);
    assert.match(out, /glossary: 30 个术语/);
    assert.match(out, /候选总数 293/);
  });
});

describe('词库校验函数', () => {
  it('占位符集合不一致时报错', () => {
    const errors = [];
    const fail = (file, message) => errors.push(`${file}: ${message}`);
    const doc = makeHeader({ kind: 'main', entries: [makeEntry({ en: 'Open {name}', zh: '打开' })] });
    checkDictionary('main.json', doc, 'main', { allowSame: () => false, requireCjkOrUppercase: true }, fail);
    assert.ok(errors.some((e) => e.includes('占位符集合不一致')));
  });

  it('重复 key 时报错', () => {
    const errors = [];
    const fail = (file, message) => errors.push(`${file}: ${message}`);
    const doc = makeHeader({ kind: 'main', entries: [makeEntry(), makeEntry()] });
    checkDictionary('main.json', doc, 'main', { allowSame: () => false, requireCjkOrUppercase: true }, fail);
    assert.ok(errors.some((e) => e.includes('key 重复')));
  });

  it('术语状态非法时报错', () => {
    const errors = [];
    const fail = (file, message) => errors.push(`${file}: ${message}`);
    const doc = makeHeader({
      source: '官方词条',
      conventions: ['统一术语'],
      terms: [{ en: 'Agent', zh: '智能体', keepEnglish: false, note: '测试', status: 'draft' }],
    });
    checkGlossary(doc, fail);
    assert.ok(errors.some((e) => e.includes('status 非法')));
  });

  it('白名单覆盖度不自洽时报错', () => {
    const errors = [];
    const fail = (file, message) => errors.push(`${file}: ${message}`);
    const doc = makeHeader({
      description: '白名单',
      candidateTotal: 1,
      officialCovered: [],
      keepEnglish: [],
      excluded: [],
      extraRendererEntries: [],
    });
    checkWhitelist(doc, [], [], fail);
    assert.ok(errors.some((e) => e.includes('候选覆盖数不自洽')));
  });
});
