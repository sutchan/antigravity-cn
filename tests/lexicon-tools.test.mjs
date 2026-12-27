// tests/lexicon-tools.test.mjs v1.0.0
// 词库人工终审工具（review-lexicon）与 M4 边界静态审计（audit-boundaries）工具测试。

import assert from 'node:assert/strict';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { auditBoundaries, renderAuditText, CATEGORIES } from '../scripts/audit-boundaries.mjs';
import { buildReviewData, renderReviewMarkdown, sampleEntries } from '../scripts/review-lexicon.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

describe('词库人工终审工具', () => {
  it('统计词库条数与审校状态，当前全部为 ai-reviewed 待终审', () => {
    const data = buildReviewData(ROOT);
    assert.equal(data.main.entries.length, 270);
    assert.equal(data.renderer.entries.length, 197);
    assert.equal(data.main.status['ai-reviewed'], 270);
    assert.equal(data.renderer.status['ai-reviewed'], 197);
    assert.ok(data.glossary.terms.length >= 30);
    assert.equal(Object.values(data.glossary.status).reduce((a, b) => a + b, 0), data.glossary.terms.length);
  });

  it('抽样可复现且 0 表示全量排序输出', () => {
    const data = buildReviewData(ROOT);
    const a = sampleEntries(data.main.entries, 8, 20261226).map((e) => e.key);
    const b = sampleEntries(data.main.entries, 8, 20261226).map((e) => e.key);
    assert.deepEqual(a, b);
    assert.equal(a.length, 8);
    assert.equal(new Set(a).size, 8);
    const all = sampleEntries(data.main.entries, 0);
    assert.equal(all.length, data.main.entries.length);
    const sorted = [...all].map((e) => e.key);
    assert.deepEqual(sorted, [...sorted].sort((x, y) => x.localeCompare(y)));
  });

  it('Markdown 对照表含审校勾选列并支持模块筛选', () => {
    const data = buildReviewData(ROOT);
    const wsl = renderReviewMarkdown(data, { kind: 'main', module: 'wsl', sample: 0, seed: 1 });
    assert.match(wsl, /主进程词库（main\.json）抽样 5 \/ 5 条/);
    assert.match(wsl, /\| \[ \] \| `wsl\./);
    assert.doesNotMatch(wsl, /渲染层词库/);
    assert.doesNotMatch(wsl, /术语表/);
    assert.match(wsl, /模块 wsl：5 条/);
    const none = renderReviewMarkdown(data, { kind: 'renderer', status: 'reviewed', sample: 5 });
    assert.match(none, /渲染层词库（renderer-extra\.json）抽样 0 \/ 0 条/);
  });

  it('CLI --format json 输出可解析结果', () => {
    const res = spawnSync(process.execPath, [
      path.join(ROOT, 'scripts', 'review-lexicon.mjs'), '--kind', 'glossary', '--sample', '3', '--format', 'json',
    ], { encoding: 'utf8' });
    assert.equal(res.status, 0, res.stderr);
    const parsed = JSON.parse(res.stdout);
    assert.equal(parsed.options.kind, 'glossary');
    assert.equal(parsed.options.sample, 3);
    assert.ok(parsed.data.glossary.terms.length >= 30);
  });
});

describe('M4 边界静态审计', () => {
  it('所有静态类别的词条覆盖与运行时钩子符号均通过', () => {
    const report = auditBoundaries({ root: ROOT });
    assert.equal(report.scope, 'static-only');
    assert.equal(report.categories.length, CATEGORIES.length);
    assert.equal(report.summary.categoriesCovered, report.summary.categoriesTotal);
    assert.equal(report.summary.hooksOk, report.summary.hooksTotal);
    assert.equal(report.summary.passed, true);
    assert.equal(report.summary.unreviewedEntries, 467);
    assert.ok(report.categories.every((item) => item.total > 0 && item.translated === item.total));
    assert.ok(report.categories.find((item) => item.id === 'wsl').total >= 5);
    const text = renderAuditText(report);
    assert.match(text, /通过/);
    assert.match(text, /13\/13 存在/);
    assert.match(text, /不代表真实桌面交互验收/);
  });

  it('CLI --json 输出审计报告并可写出文件', () => {
    const res = spawnSync(process.execPath, [
      path.join(ROOT, 'scripts', 'audit-boundaries.mjs'), '--json',
    ], { encoding: 'utf8' });
    assert.equal(res.status, 0, res.stderr);
    const report = JSON.parse(res.stdout);
    assert.equal(report.summary.passed, true);
    assert.equal(report.hooks.length, report.summary.hooksTotal);
  });
});
