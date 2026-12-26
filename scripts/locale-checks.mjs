// scripts/locale-checks.mjs v1.0.1
// 补充词库（渲染层/主进程）与术语表的结构、占位符、译文完整性和术语一致性校验。

import {
  FILES, HAN_RE, PLACEHOLDER_RE, KEY_RE, DICT_STATUS, GLOSSARY_STATUS,
  isNonEmptyString, isPlainObject, samePlaceholders, hasForbiddenControl, checkHeader,
} from './locale-utils.mjs';

export function checkDictionary(file, doc, kind, options, fail) {
  if (!checkHeader(file, doc, kind, fail)) return [];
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
      hasForbiddenControl(file, `${label}.en`, entry.en, !isRenderer, fail);
    }
    if (!isNonEmptyString(entry.zh)) fail(file, `${label} zh 不能为空`);
    else {
      hasForbiddenControl(file, `${label}.zh`, entry.zh, true, fail);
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
      samePlaceholders(file, label, entry.en, entry.zh, fail);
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

export function checkGlossary(doc, fail) {
  const file = FILES.glossary;
  if (!checkHeader(file, doc, undefined, fail)) return [];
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
