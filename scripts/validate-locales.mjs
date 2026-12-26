#!/usr/bin/env node
// scripts/validate-locales.mjs v1.0.0
// 校验 locales/zh-CN/ 补充词库、术语表与白名单的结构、占位符、重复项与译文完整性。
// 用法：node scripts/validate-locales.mjs

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const LOCALE_DIR = path.join(ROOT, 'locales', 'zh-CN');

const FILES = {
  renderer: 'renderer-extra.json',
  main: 'main.json',
  glossary: 'glossary.json',
  whitelist: 'whitelist.json',
};

const errors = [];
const fail = (file, message) => errors.push(`${file}: ${message}`);
const isNonEmptyString = (v) => typeof v === 'string' && v.trim().length > 0;
const isPlainObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);
const HAN_RE = /\p{Script=Han}/u;
const PLACEHOLDER_RE = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
// C0 控制字符（保留 \t \n \r）与双向覆盖/隔离控制符
const FORBIDDEN_CTRL_RE = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F\u202A-\u202E\u2066-\u2069]/;
const KEY_RE = /^[a-z][A-Za-z0-9]*(\.[A-Za-z0-9]+)+$/;
const DATE_RE = /^\d{4}-\d{2}-\d{2}$/;
const DICT_STATUS = new Set(['ai-reviewed', 'reviewed']);
const GLOSSARY_STATUS = new Set(['official', 'ai-reviewed', 'reviewed']);

function loadJson(file) {
  const full = path.join(LOCALE_DIR, file);
  try {
    return JSON.parse(fs.readFileSync(full, 'utf8'));
  } catch (err) {
    fail(file, `无法读取或解析 JSON：${err.message}`);
    return null;
  }
}

function placeholderSet(text) {
  const set = new Set();
  for (const m of text.matchAll(PLACEHOLDER_RE)) set.add(m[1]);
  return [...set].sort();
}

function samePlaceholders(file, label, en, zh) {
  const a = placeholderSet(en).join(',');
  const b = placeholderSet(zh).join(',');
  if (a !== b) fail(file, `${label} 占位符集合不一致：en=[${a}] zh=[${b}]`);
}

function hasForbiddenControl(file, label, text, allowNewline) {
  const re = allowNewline
    ? FORBIDDEN_CTRL_RE
    : /[\u0000-\u0008\u000A\u000B\u000C\u000E-\u001F\u007F\u202A-\u202E\u2066-\u2069]/;
  if (re.test(text)) fail(file, `${label} 含非法控制字符`);
}

function checkHeader(file, doc, kind) {
  if (!isPlainObject(doc)) {
    fail(file, '顶层必须是对象');
    return false;
  }
  if (doc.schemaVersion !== 1) fail(file, `schemaVersion 应为 1（当前 ${JSON.stringify(doc.schemaVersion)}）`);
  if (doc.locale !== 'zh-CN') fail(file, `locale 应为 zh-CN（当前 ${JSON.stringify(doc.locale)}）`);
  if (kind && doc.kind !== kind) fail(file, `kind 应为 ${kind}（当前 ${JSON.stringify(doc.kind)}）`);
  if (!isNonEmptyString(doc.baseline) && !isNonEmptyString(doc.description)) {
    fail(file, '缺少 baseline/description');
  }
  if (typeof doc.updatedAt !== 'string' || !DATE_RE.test(doc.updatedAt)) {
    fail(file, `updatedAt 应为 YYYY-MM-DD（当前 ${JSON.stringify(doc.updatedAt)}）`);
  }
  return true;
}

function checkDictionary(file, doc, kind, options) {
  if (!checkHeader(file, doc, kind)) return [];
  if (!isNonEmptyString(doc.description)) fail(file, '缺少 description');
  if (!Array.isArray(doc.entries) || doc.entries.length === 0) {
    fail(file, 'entries 必须为非空数组');
    return [];
  }
  const seenKeys = new Set();
  const seenEn = new Set();
  const cleaned = [];
  doc.entries.forEach((entry, index) => {
    const label = `entries[${index}]${entry && entry.key ? `(${entry.key})` : ''}`;
    if (!isPlainObject(entry)) {
      fail(file, `${label} 不是对象`);
      return;
    }
    const isRenderer = kind === 'renderer-extra';
    if (!isNonEmptyString(entry.key)) fail(file, `${label} key 不能为空`);
    else {
      if (entry.key !== entry.key.trim()) fail(file, `${label} key 不能含首尾空白`);
      if (isRenderer) {
        if (KEY_RE.test(entry.key)) fail(file, `${label} 渲染层 key 应为英文原文而不是点分标识`);
        if (entry.key.includes('\n')) fail(file, `${label} key 不能含换行`);
      } else if (!KEY_RE.test(entry.key)) {
        fail(file, `${label} 主进程 key 应为点分标识（如 menu.newWindow）`);
      }
      if (seenKeys.has(entry.key)) fail(file, `${label} key 重复`);
      seenKeys.add(entry.key);
    }
    if (!isNonEmptyString(entry.en)) fail(file, `${label} en 不能为空`);
    else {
      if (isRenderer) {
        if (entry.key !== entry.en) fail(file, `${label} 渲染层 key 必须等于 en 原文`);
        if (entry.en !== entry.en.trim()) fail(file, `${label} en 不能含首尾空白`);
        if (entry.en.includes('\n')) fail(file, `${label} en 不能含换行`);
        if (seenEn.has(entry.en)) fail(file, `${label} en 重复`);
        seenEn.add(entry.en);
      }
      hasForbiddenControl(file, `${label}.en`, entry.en, !isRenderer);
    }
    if (!isNonEmptyString(entry.zh)) fail(file, `${label} zh 不能为空`);
    else {
      hasForbiddenControl(file, `${label}.zh`, entry.zh, true);
      if (entry.zh.includes('${')) fail(file, `${label}.zh 含未转换的 \${} 占位符`);
      if (entry.zh.includes('...')) fail(file, `${label}.zh 省略号应统一为 …`);
    }
    if (!isNonEmptyString(entry.module)) fail(file, `${label} module 不能为空`);
    if (!isNonEmptyString(entry.location)) fail(file, `${label} location 不能为空`);
    if (typeof entry.note !== 'string') fail(file, `${label} note 必须为字符串（可为空）`);
    if (!DICT_STATUS.has(entry.status)) {
      fail(file, `${label} status 非法：${JSON.stringify(entry.status)}（允许 ${[...DICT_STATUS].join('/')}）`);
    }
    if (isNonEmptyString(entry.en) && isNonEmptyString(entry.zh)) {
      if (entry.en.includes('${')) fail(file, `${label}.en 含未转换的 \${} 占位符`);
      samePlaceholders(file, label, entry.en, entry.zh);
      const same = entry.en.trim() === entry.zh.trim();
      if (same) {
        if (!options.allowSame(entry)) {
          fail(file, `${label} 译文与英文相同且未列入白名单 sameAsEnAllowed`);
        }
      } else if (options.requireCjkOrUppercase) {
        // 去掉占位符后若仍含英文小写且完全没有中文，视为明显未翻译
        const stripped = entry.zh.replace(PLACEHOLDER_RE, '');
        if (/[A-Za-z]/.test(stripped) && /[a-z]/.test(stripped) && !HAN_RE.test(entry.zh)) {
          fail(file, `${label} 疑似未翻译：译文含英文小写且不含中文`);
        }
      }
    }
    cleaned.push(entry);
  });
  return cleaned;
}

function checkGlossary(doc) {
  const file = FILES.glossary;
  if (!checkHeader(file, doc)) return [];
  if (!isNonEmptyString(doc.source)) fail(file, '缺少 source');
  if (!Array.isArray(doc.conventions) || doc.conventions.length === 0) {
    fail(file, 'conventions 必须为非空数组');
  } else {
    doc.conventions.forEach((c, i) => {
      if (!isNonEmptyString(c)) fail(file, `conventions[${i}] 不能为空`);
    });
  }
  if (!Array.isArray(doc.terms) || doc.terms.length === 0) {
    fail(file, 'terms 必须为非空数组');
    return [];
  }
  const seen = new Set();
  doc.terms.forEach((term, index) => {
    const label = `terms[${index}]${term && term.en ? `(${term.en})` : ''}`;
    if (!isPlainObject(term)) {
      fail(file, `${label} 不是对象`);
      return;
    }
    if (!isNonEmptyString(term.en)) fail(file, `${label} en 不能为空`);
    else {
      if (seen.has(term.en)) fail(file, `${label} en 重复`);
      seen.add(term.en);
    }
    if (!isNonEmptyString(term.zh)) fail(file, `${label} zh 不能为空`);
    if (typeof term.keepEnglish !== 'boolean') fail(file, `${label} keepEnglish 必须为布尔值`);
    if (!isNonEmptyString(term.note)) fail(file, `${label} note 不能为空`);
    if (!GLOSSARY_STATUS.has(term.status)) {
      fail(file, `${label} status 非法：${JSON.stringify(term.status)}`);
    }
    if (isNonEmptyString(term.en) && isNonEmptyString(term.zh)) {
      if (term.keepEnglish) {
        if (term.zh !== term.en) fail(file, `${label} keepEnglish=true 时 zh 必须等于 en`);
      } else {
        if (term.zh === term.en) fail(file, `${label} 译文与英文相同且未标记 keepEnglish`);
        if (!HAN_RE.test(term.zh)) fail(file, `${label} 译文不含中文`);
      }
    }
  });
  return doc.terms;
}

function checkWhitelist(doc, rendererEntries, mainEntries) {
  const file = FILES.whitelist;
  if (!checkHeader(file, doc, undefined)) return;
  if (!isNonEmptyString(doc.description)) fail(file, '缺少 description');
  if (!Number.isInteger(doc.candidateTotal) || doc.candidateTotal <= 0) {
    fail(file, 'candidateTotal 必须为正整数');
  }
  const rendererSet = new Set(rendererEntries.map((e) => e.en));
  const mainEntriesByKey = new Map(mainEntries.map((e) => [e.key, e]));

  const categories = ['officialCovered', 'keepEnglish', 'excluded', 'extraRendererEntries'];
  const seenAcross = new Map();
  const claim = (category, en) => {
    if (seenAcross.has(en)) fail(file, `${category} 的 en 与 ${seenAcross.get(en)} 重复：${JSON.stringify(en)}`);
    else seenAcross.set(en, category);
  };

  if (!Array.isArray(doc.officialCovered)) fail(file, 'officialCovered 必须为数组');
  else {
    const seen = new Set();
    doc.officialCovered.forEach((item, i) => {
      const label = `officialCovered[${i}]`;
      if (!isPlainObject(item)) return fail(file, `${label} 不是对象`);
      if (!isNonEmptyString(item.en)) fail(file, `${label} en 不能为空`);
      else {
        if (seen.has(item.en)) fail(file, `${label} en 重复`);
        seen.add(item.en);
        claim('officialCovered', item.en);
        if (rendererSet.has(item.en)) fail(file, `${label} 与 renderer-extra 重复（官方已覆盖项不应再进补充词库）`);
      }
      if (!Array.isArray(item.officialIds) || item.officialIds.length === 0 ||
          !item.officialIds.every((id) => typeof id === 'string' && /^\d+$/.test(id))) {
        fail(file, `${label} officialIds 必须为非空数字字符串数组`);
      }
      if (!isNonEmptyString(item.note)) fail(file, `${label} note 不能为空`);
    });
  }

  if (!Array.isArray(doc.keepEnglish)) fail(file, 'keepEnglish 必须为数组');
  else {
    const seen = new Set();
    doc.keepEnglish.forEach((item, i) => {
      const label = `keepEnglish[${i}]`;
      if (!isPlainObject(item)) return fail(file, `${label} 不是对象`);
      if (!isNonEmptyString(item.en)) fail(file, `${label} en 不能为空`);
      else {
        if (seen.has(item.en)) fail(file, `${label} en 重复`);
        seen.add(item.en);
        claim('keepEnglish', item.en);
        if (rendererSet.has(item.en)) fail(file, `${label} 不应同时出现在 renderer-extra`);
      }
      if (item.category !== 'keep-english') fail(file, `${label} category 应为 keep-english`);
      if (!isNonEmptyString(item.reason)) fail(file, `${label} reason 不能为空`);
      if (!isNonEmptyString(item.location)) fail(file, `${label} location 不能为空`);
    });
  }

  if (!Array.isArray(doc.excluded)) fail(file, 'excluded 必须为数组');
  else {
    const seen = new Set();
    doc.excluded.forEach((item, i) => {
      const label = `excluded[${i}]`;
      if (!isPlainObject(item)) return fail(file, `${label} 不是对象`);
      if (!isNonEmptyString(item.en)) fail(file, `${label} en 不能为空`);
      else {
        if (seen.has(item.en)) fail(file, `${label} en 重复`);
        seen.add(item.en);
        claim('excluded', item.en);
        if (rendererSet.has(item.en)) fail(file, `${label} 不应同时出现在 renderer-extra`);
      }
      if (!isNonEmptyString(item.category)) fail(file, `${label} category 不能为空`);
      if (!isNonEmptyString(item.reason)) fail(file, `${label} reason 不能为空`);
      if (!isNonEmptyString(item.location)) fail(file, `${label} location 不能为空`);
    });
  }

  if (!Array.isArray(doc.extraRendererEntries)) fail(file, 'extraRendererEntries 必须为数组');
  else {
    doc.extraRendererEntries.forEach((en, i) => {
      const label = `extraRendererEntries[${i}]`;
      if (!isNonEmptyString(en)) fail(file, `${label} 必须为非空字符串`);
      else {
        claim('extraRendererEntries', en);
        if (!rendererSet.has(en)) fail(file, `${label} 在 renderer-extra.json 中不存在：${JSON.stringify(en)}`);
      }
    });
  }

  if (Array.isArray(doc.sameAsEnAllowed)) {
    const seen = new Set();
    doc.sameAsEnAllowed.forEach((item, i) => {
      const label = `sameAsEnAllowed[${i}]`;
      if (!isPlainObject(item)) return fail(file, `${label} 不是对象`);
      if (!isNonEmptyString(item.en)) fail(file, `${label} en 不能为空`);
      if (!isNonEmptyString(item.reason)) fail(file, `${label} reason 不能为空`);
      const pair = `${item.key ?? ''}|${item.en ?? ''}`;
      if (seen.has(pair)) fail(file, `${label} 重复`);
      seen.add(pair);
      const exists = item.key
        ? mainEntriesByKey.get(item.key)?.en === item.en
        : mainEntries.some((e) => e.en === item.en) || rendererEntries.some((e) => e.en === item.en);
      if (!exists) fail(file, `${label} 未匹配到词库条目：${JSON.stringify(item)}`);
    });
  }

  // 覆盖度自洽：官方覆盖 + 渲染层候选译文（扣除扫描外补充）+ 保留英文 + 排除 = candidateTotal
  if (Array.isArray(doc.officialCovered) && Array.isArray(doc.keepEnglish) &&
      Array.isArray(doc.excluded) && Array.isArray(doc.extraRendererEntries) &&
      Number.isInteger(doc.candidateTotal)) {
    const extraCount = doc.extraRendererEntries.length;
    const translatedCandidates = rendererEntries.length - extraCount;
    const sum = doc.officialCovered.length + translatedCandidates + doc.keepEnglish.length + doc.excluded.length;
    if (sum !== doc.candidateTotal) {
      fail(file, `候选覆盖数不自洽：officialCovered(${doc.officialCovered.length}) + renderer候选译文(${translatedCandidates}) + keepEnglish(${doc.keepEnglish.length}) + excluded(${doc.excluded.length}) = ${sum}，应等于 candidateTotal(${doc.candidateTotal})`);
    }
  }

  return doc;
}

const docs = {
  renderer: loadJson(FILES.renderer),
  main: loadJson(FILES.main),
  glossary: loadJson(FILES.glossary),
  whitelist: loadJson(FILES.whitelist),
};

const allowedSamePairs = new Set();
if (docs.whitelist && Array.isArray(docs.whitelist.sameAsEnAllowed)) {
  for (const item of docs.whitelist.sameAsEnAllowed) {
    if (isPlainObject(item)) allowedSamePairs.add(`${item.key ?? ''}|${item.en ?? ''}`);
  }
}
const allowSame = (entry) => allowedSamePairs.has(`${entry.key}|${entry.en}`) || allowedSamePairs.has(`|${entry.en}`);

const rendererEntries = docs.renderer
  ? checkDictionary(FILES.renderer, docs.renderer, 'renderer-extra', { allowSame, requireCjkOrUppercase: true })
  : [];
const mainEntries = docs.main
  ? checkDictionary(FILES.main, docs.main, 'main', { allowSame, requireCjkOrUppercase: true })
  : [];
const terms = docs.glossary ? checkGlossary(docs.glossary) : [];
const whitelist = docs.whitelist ? checkWhitelist(docs.whitelist, rendererEntries, mainEntries) : null;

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
