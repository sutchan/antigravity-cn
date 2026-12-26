// scripts/whitelist-checks.mjs v1.0.1
// 白名单各分类的互斥性、字段规范与候选覆盖度自洽校验。

import { FILES, isNonEmptyString, isPlainObject, checkHeader } from './locale-utils.mjs';

export function checkWhitelist(doc, rendererEntries, mainEntries, fail) {
  const file = FILES.whitelist;
  if (!checkHeader(file, doc, undefined, fail)) return;
  if (!isNonEmptyString(doc.description)) fail(file, '缺少 description');
  if (!Number.isInteger(doc.candidateTotal) || doc.candidateTotal <= 0) {
    fail(file, 'candidateTotal 必须为正整数');
  }
  const rendererSet = new Set(rendererEntries.map((e) => e.en));
  const mainEntriesByKey = new Map(mainEntries.map((e) => [e.key, e]));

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
