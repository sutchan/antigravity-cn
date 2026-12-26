#!/usr/bin/env node
// scripts/validate-locales.mjs v1.0.1
// 校验 locales/zh-CN/ 补充词库、术语表与白名单的结构、占位符、重复项与译文完整性。
// 用法：node scripts/validate-locales.mjs

import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { FILES, isPlainObject, loadJson } from './locale-utils.mjs';
import { checkDictionary, checkGlossary } from './locale-checks.mjs';
import { checkWhitelist } from './whitelist-checks.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const LOCALE_DIR = path.join(ROOT, 'locales', 'zh-CN');

const errors = [];
const fail = (file, message) => errors.push(`${file}: ${message}`);

const docs = {
  renderer: loadJson(LOCALE_DIR, FILES.renderer, fail),
  main: loadJson(LOCALE_DIR, FILES.main, fail),
  glossary: loadJson(LOCALE_DIR, FILES.glossary, fail),
  whitelist: loadJson(LOCALE_DIR, FILES.whitelist, fail),
};

const allowedSamePairs = new Set();
if (docs.whitelist && Array.isArray(docs.whitelist.sameAsEnAllowed)) {
  for (const item of docs.whitelist.sameAsEnAllowed) {
    if (isPlainObject(item)) allowedSamePairs.add(`${item.key ?? ''}|${item.en ?? ''}`);
  }
}
const allowSame = (entry) => allowedSamePairs.has(`${entry.key}|${entry.en}`) || allowedSamePairs.has(`|${entry.en}`);
const dictOptions = { allowSame, requireCjkOrUppercase: true };

const rendererEntries = docs.renderer
  ? checkDictionary(FILES.renderer, docs.renderer, 'renderer-extra', dictOptions, fail)
  : [];
const mainEntries = docs.main
  ? checkDictionary(FILES.main, docs.main, 'main', dictOptions, fail)
  : [];
const terms = docs.glossary ? checkGlossary(docs.glossary, fail) : [];
const whitelist = docs.whitelist ? checkWhitelist(docs.whitelist, rendererEntries, mainEntries, fail) : null;

if (errors.length > 0) {
  console.error(`本地化词库校验失败（${errors.length} 个问题）：`);
  for (const e of errors) console.error('  - ' + e);
  process.exitCode = 1;
} else {
  console.log('本地化词库校验通过。');
  console.log(`  renderer-extra: ${rendererEntries.length} 条（含扫描外补充 ${whitelist?.extraRendererEntries?.length ?? 0} 条）`);
  console.log(`  main: ${mainEntries.length} 条`);
  console.log(`  glossary: ${terms.length} 个术语，${docs.glossary?.conventions?.length ?? 0} 条约定`);
  console.log(`  whitelist: officialCovered ${whitelist?.officialCovered?.length ?? 0}、keepEnglish ${whitelist?.keepEnglish?.length ?? 0}、excluded ${whitelist?.excluded?.length ?? 0}，候选总数 ${whitelist?.candidateTotal ?? 0}`);
}
