"use strict";
// patch/runtime/translator.js v1.1.1
// 纯函数翻译核心：精确匹配 + 占位符模板匹配（主进程字符串）与 HTML/data URL 文本翻译。
// HTML 翻译支持含内联标签（如 <b>）的整句词条与属性；注入到应用：dist/agy-i18n-translator.js。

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

var ENTITY_DECODE = { amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'", apos: "'", nbsp: " " };

function decodeEntities(text) {
  return String(text).replace(/&(amp|lt|gt|quot|#39|apos|nbsp);/g, function (all, name) {
    return Object.prototype.hasOwnProperty.call(ENTITY_DECODE, name) ? ENTITY_DECODE[name] : all;
  });
}

function encodeTextEntities(text) {
  return String(text).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function encodeAttrEntities(text) {
  return encodeTextEntities(text).replace(/"/g, "&quot;");
}

function translateHtml(html, translator) {
  if (typeof html !== "string" || !html) return html;
  var out = html.replace(/<html\b([^>]*)>/i, function (all, attrs) {
    if (/\blang\s*=/i.test(attrs)) {
      return "<html" + attrs.replace(/\blang\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)/i, 'lang="zh-CN"') + ">";
    }
    return "<html lang=\"zh-CN\"" + attrs + ">";
  });
  var parts = out.split(/(<script\b[\s\S]*?<\/script>|<style\b[\s\S]*?<\/style>)/i);
  for (var i = 0; i < parts.length; i += 2) {
    var seg = parts[i];
    seg = seg.replace(/>([^<]+)</g, function (all, raw) {
      if (!ASCII_RE.test(raw)) return all;
      var decoded = decodeEntities(raw);
      var translated = translator.translateText(decoded);
      if (translated === decoded) return all;
      return ">" + encodeTextEntities(translated) + "<";
    });
    seg = seg.replace(/\b(title|placeholder|aria-label|alt|value)\s*=\s*("([^"]*)"|'([^']*)')/gi, function (all, attr, whole, dq, sq) {
      var quote = dq !== undefined ? '"' : "'";
      var rawValue = dq !== undefined ? dq : sq;
      var decoded = decodeEntities(rawValue);
      var translated = translator.translateText(decoded);
      if (translated === decoded) return all;
      return attr + "=" + quote + encodeAttrEntities(translated) + quote;
    });
    // 含内联标签的整句词条（如向导说明段落的 <b>Antigravity IDE</b>）按完整 innerHTML 匹配
    seg = seg.replace(/(<(p|h1|h2|h3|h4|title|button|label|span|div|li|a)\b[^>]*>)([\s\S]*?)(<\/\2>)/gi, function (all, open, tag, inner, close) {
      if (!ASCII_RE.test(inner)) return all;
      var translatedInner = translator.translateText(inner);
      return translatedInner === inner ? all : open + translatedInner + close;
    });
    parts[i] = seg;
  }
  return parts.join("");
}

function translateDataUrl(url, translator) {
  if (typeof url !== "string" || !/^data:text\/html/i.test(url)) return url;
  var comma = url.indexOf(",");
  if (comma < 0) return url;
  var meta = url.slice(0, comma);
  var body = url.slice(comma + 1);
  try {
    var html;
    if (/;base64/i.test(meta)) {
      if (typeof Buffer === "undefined") return url;
      html = Buffer.from(body, "base64").toString("utf8");
    } else {
      html = decodeURIComponent(body);
    }
    var translated = translateHtml(html, translator);
    if (translated === html) return url;
    return meta + "," + encodeURIComponent(translated);
  } catch (_) {
    return url;
  }
}

module.exports = {
  createTranslator: createTranslator,
  translateHtml: translateHtml,
  translateDataUrl: translateDataUrl,
  decodeEntities: decodeEntities,
};
