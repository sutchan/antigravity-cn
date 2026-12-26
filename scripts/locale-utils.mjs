// scripts/locale-utils.mjs v1.0.1
// 词库校验的公共常量与工具函数，供 locale-checks / whitelist-checks / validate-locales 复用。

import fs from 'node:fs';
import path from 'node:path';

export const FILES = {
  renderer: 'renderer-extra.json',
  main: 'main.json',
  glossary: 'glossary.json',
  whitelist: 'whitelist.json',
};

export const HAN_RE = /\p{Script=Han}/u;
export const PLACEHOLDER_RE = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
// C0 控制字符（保留 \t \n \r）与双向覆盖/隔离控制符
export const FORBIDDEN_CTRL_RE = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F\u202A-\u202E\u2066-\u2069]/;
export const KEY_RE = /^[a-z][A-Za-z0-9]*(\.[A-Za-z0-9]+)+$/;
const DATE_RE = /^\d{4}-\d{2}-\d{2}$/;
export const DICT_STATUS = new Set(['ai-reviewed', 'reviewed']);
export const GLOSSARY_STATUS = new Set(['official', 'ai-reviewed', 'reviewed']);

export const isNonEmptyString = (v) => typeof v === 'string' && v.trim().length > 0;
export const isPlainObject = (v) => v !== null && typeof v === 'object' && !Array.isArray(v);

export function loadJson(localeDir, file, fail) {
  const full = path.join(localeDir, file);
  try {
    return JSON.parse(fs.readFileSync(full, 'utf8'));
  } catch (err) {
    fail(file, `无法读取或解析 JSON：${err.message}`);
    return null;
  }
}

export function placeholderSet(text) {
  const set = new Set();
  for (const m of text.matchAll(PLACEHOLDER_RE)) set.add(m[1]);
  return [...set].sort();
}

export function samePlaceholders(file, label, en, zh, fail) {
  const a = placeholderSet(en).join(',');
  const b = placeholderSet(zh).join(',');
  if (a !== b) fail(file, `${label} 占位符集合不一致：en=[${a}] zh=[${b}]`);
}

export function hasForbiddenControl(file, label, text, allowNewline, fail) {
  const re = allowNewline
    ? FORBIDDEN_CTRL_RE
    : /[\u0000-\u0008\u000A\u000B\u000C\u000E-\u001F\u007F\u202A-\u202E\u2066-\u2069]/;
  if (re.test(text)) fail(file, `${label} 含非法控制字符`);
}

export function checkHeader(file, doc, kind, fail) {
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
