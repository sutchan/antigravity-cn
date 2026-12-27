"use strict";
// patch/runtime/translator-html.js v1.0.1
// HTML 与 data URL 翻译支持：构建期由 buildTranslatorScript 内联进 translator.js，
// 与主文件共用 ASCII_RE，最终注入为自包含单文件 dist/agy-i18n-translator.js。

var ENTITY_DECODE = { amp: "&", lt: "<", gt: ">", quot: '"', "#39": "'", apos: "'", nbsp: " " };
var B64_CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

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

function utf8Bytes(text) {
  if (typeof TextEncoder === "function") return new TextEncoder().encode(text);
  if (typeof Buffer !== "undefined") return Buffer.from(text, "utf8");
  return null;
}

function encodeBase64Utf8(text) {
  var bytes = utf8Bytes(text);
  if (!bytes) return null;
  var out = "";
  for (var i = 0; i < bytes.length; i += 3) {
    var b0 = bytes[i];
    var b1 = i + 1 < bytes.length ? bytes[i + 1] : 0;
    var b2 = i + 2 < bytes.length ? bytes[i + 2] : 0;
    out += B64_CHARS[b0 >> 2] + B64_CHARS[((b0 & 3) << 4) | (b1 >> 4)];
    out += i + 1 < bytes.length ? B64_CHARS[((b1 & 15) << 2) | (b2 >> 6)] : "=";
    out += i + 2 < bytes.length ? B64_CHARS[b2 & 63] : "=";
  }
  return out;
}

function decodeBase64Utf8(text) {
  var clean = String(text).replace(/\s+/g, "");
  if (!/^[A-Za-z0-9+/]*={0,2}$/.test(clean) || clean.length % 4 !== 0) return null;
  var bytes = [];
  for (var i = 0; i < clean.length; i += 4) {
    var c0 = B64_CHARS.indexOf(clean[i]);
    var c1 = B64_CHARS.indexOf(clean[i + 1]);
    var c2 = clean[i + 2] === "=" ? -1 : B64_CHARS.indexOf(clean[i + 2]);
    var c3 = clean[i + 3] === "=" ? -1 : B64_CHARS.indexOf(clean[i + 3]);
    if (c0 < 0 || c1 < 0 || c2 < -1 || c3 < -1) return null;
    bytes.push((c0 << 2) | (c1 >> 4));
    if (c2 >= 0) bytes.push(((c1 & 15) << 4) | (c2 >> 2));
    if (c3 >= 0) bytes.push(((c2 & 3) << 6) | c3);
  }
  if (typeof TextDecoder === "function") {
    try {
      return new TextDecoder("utf-8", { fatal: true }).decode(new Uint8Array(bytes));
    } catch (_) {
      return null;
    }
  }
  if (typeof Buffer !== "undefined") return Buffer.from(bytes).toString("utf8");
  return null;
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
  var isBase64 = /;base64/i.test(meta);
  try {
    // base64 输入输出必须一致，否则会保留 ;base64 却写入 percent-encoded 正文导致乱码
    var html = isBase64 ? decodeBase64Utf8(body) : decodeURIComponent(body);
    if (typeof html !== "string") return url;
    var translated = translateHtml(html, translator);
    if (translated === html) return url;
    if (isBase64) {
      var encoded = encodeBase64Utf8(translated);
      return encoded === null ? url : meta + "," + encoded;
    }
    return meta + "," + encodeURIComponent(translated);
  } catch (_) {
    return url;
  }
}
