"use strict";
// patch/runtime/translator.js v1.2.0
// 纯函数翻译核心：精确匹配 + 占位符模板匹配（主进程字符串）。
// HTML/data URL 支持由 translator-html.js 在构建期内联，最终注入为单文件 dist/agy-i18n-translator.js。

var PLACEHOLDER_RE = /\{([A-Za-z_][A-Za-z0-9_]*)\}/g;
var ASCII_RE = /[A-Za-z]/;

function escapeRegex(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function literalLength(en) {
  return en.replace(PLACEHOLDER_RE, "").replace(/\s+/g, "").length;
}

function compileTemplate(en, zh) {
  var names = [];
  var pieces = [];
  var last = 0;
  var match;
  PLACEHOLDER_RE.lastIndex = 0;
  while ((match = PLACEHOLDER_RE.exec(en)) !== null) {
    pieces.push(escapeRegex(en.slice(last, match.index)));
    pieces.push("([\\s\\S]*?)");
    names.push(match[1]);
    last = match.index + match[0].length;
  }
  if (names.length === 0) return null;
  pieces.push(escapeRegex(en.slice(last)));
  return {
    names: names,
    regex: new RegExp("^" + pieces.join("") + "$"),
    zh: zh,
    literal: literalLength(en),
    // 单词字面量模板（如 "Open {appName}"）需限制占位符值，防止把 "Open in Code Search" 误吞成 "Open + in Code Search"
    singleWordLiteral: /^[A-Za-z]+$/.test(en.replace(PLACEHOLDER_RE, "").trim()),
  };
}

function createTranslator(pairs) {
  var exact = Object.create(null);
  var templates = [];
  var list = Array.isArray(pairs) ? pairs : Object.keys(pairs || {}).map(function (k) { return [k, pairs[k]]; });
  for (var i = 0; i < list.length; i += 1) {
    var pair = list[i];
    if (!Array.isArray(pair)) continue;
    var en = pair[0];
    var zh = pair[1];
    if (typeof en !== "string" || typeof zh !== "string" || !en || !zh || en === zh) continue;
    if (!Object.prototype.hasOwnProperty.call(exact, en)) exact[en] = zh;
    if (PLACEHOLDER_RE.test(en)) {
      var rule = compileTemplate(en, zh);
      // 过短的字面量模板（如 "{fileName} {what}"）易误伤普通文本，不加入全局规则
      if (rule && rule.literal >= 4) templates.push(rule);
    }
    PLACEHOLDER_RE.lastIndex = 0;
  }
  templates.sort(function (a, b) { return b.literal - a.literal; });

  function translateCore(core, depth) {
    if (Object.prototype.hasOwnProperty.call(exact, core)) return exact[core];
    if (depth >= 2) return core;
    for (var t = 0; t < templates.length; t += 1) {
      var rule = templates[t];
      var m = rule.regex.exec(core);
      if (!m) continue;
      var vars = Object.create(null);
      var invalid = false;
      for (var n = 0; n < rule.names.length; n += 1) {
        var rawValue = m[n + 1].trim();
        // 单词字面量模板不接受以小写单词开头的占位符值，避免误匹配普通英文短语
        if (rule.singleWordLiteral && /^[a-z]+\b/.test(rawValue)) { invalid = true; break; }
        vars[rule.names[n]] = translateCore(rawValue, depth + 1);
      }
      if (invalid) continue;
      return rule.zh.replace(PLACEHOLDER_RE, function (all, name) {
        return Object.prototype.hasOwnProperty.call(vars, name) ? vars[name] : all;
      });
    }
    return core;
  }

  function translateText(text) {
    if (typeof text !== "string" || text.length === 0 || text.length > 4000 || !ASCII_RE.test(text)) {
      return text;
    }
    var m = /^(\s*)([\s\S]*?)(\s*)$/.exec(text);
    if (!m) return text;
    var core = m[2];
    if (!core || !ASCII_RE.test(core)) return text;
    var translated = translateCore(core, 0);
    return translated === core ? text : m[1] + translated + m[3];
  }

  // 托盘提示格式 "{base} ({title})" 单独处理，避免全局短模板误伤括号文本
  function translateTooltip(text) {
    if (typeof text !== "string" || !ASCII_RE.test(text)) return text;
    var m = /^([\s\S]*?) \(([\s\S]*)\)$/.exec(text);
    if (!m) return translateText(text);
    var base = translateCore(m[1].trim(), 0);
    var title = translateCore(m[2].trim(), 0);
    return base + "（" + title + "）";
  }

  return {
    translateText: translateText,
    translateTooltip: translateTooltip,
    size: Object.keys(exact).length,
    templateCount: templates.length,
  };
}

/*__AGCN_TRANSLATOR_HTML__*/

module.exports = {
  createTranslator: createTranslator,
  translateHtml: translateHtml,
  translateDataUrl: translateDataUrl,
  decodeEntities: decodeEntities,
};
