// patch/src/inject-build.mjs v1.0.2
// 词库与运行时注入脚本构建：把分段子脚本内联为单段 RENDERER_SCRIPT，并生成补丁 asar 变更集。
// 仅读取仓库本地词库与脚本，不加载任何远程资源。

import fs from "node:fs";
import path from "node:path";
import { patchAsarBuffer, readEntry } from "./asar.mjs";
import { incompatible } from "./errors.mjs";

function readJson(file) {
  try {
    return JSON.parse(fs.readFileSync(file, "utf8"));
  } catch (err) {
    throw incompatible(`无法读取词库文件：${path.basename(file)}（${err.message}）`);
  }
}

function readText(file) {
  try {
    return fs.readFileSync(file, "utf8");
  } catch (err) {
    throw incompatible(`无法读取运行时脚本：${path.basename(file)}（${err.message}）`);
  }
}

function replaceOnce(text, marker, replacement, label) {
  const parts = text.split(marker);
  if (parts.length !== 2) {
    throw incompatible(`运行时脚本缺少或重复标记：${label}`);
  }
  return parts[0] + replacement + parts[1];
}

export function buildRendererDict(localesDir) {
  const doc = readJson(path.join(localesDir, "renderer-extra.json"));
  const dict = {};
  for (const entry of doc.entries || []) {
    if (entry && typeof entry.en === "string" && typeof entry.zh === "string" && entry.en !== entry.zh) {
      dict[entry.en] = entry.zh;
    }
  }
  return dict;
}

export function buildMainPairs(localesDir) {
  const doc = readJson(path.join(localesDir, "main.json"));
  const pairs = [];
  for (const entry of doc.entries || []) {
    if (entry && typeof entry.en === "string" && typeof entry.zh === "string" && entry.en !== entry.zh) {
      pairs.push([entry.en, entry.zh]);
    }
  }
  return pairs;
}

export function buildRendererScript({ runtimeDir, localesDir }) {
  const entry = readText(path.join(runtimeDir, "renderer.js"));
  const flags = readText(path.join(runtimeDir, "renderer-flags.js"));
  const dom = readText(path.join(runtimeDir, "renderer-dom.js"));
  const dictText = JSON.stringify(buildRendererDict(localesDir));
  const domWithDict = replaceOnce(dom, "/*__AGCN_RENDERER_DICT__*/{}", dictText, "renderer-dom 词典");
  const domReady = replaceOnce(domWithDict, "/*__AGCN_ENABLE_DOM__*/true", "true", "renderer-dom 开关");
  const flagsReady = replaceOnce(entry, "/*__AGCN_RENDERER_FLAGS__*/", flags, "renderer 入口 flags");
  return replaceOnce(flagsReady, "/*__AGCN_RENDERER_DOM__*/", domReady, "renderer 入口 dom");
}

export function buildCoreScript({ runtimeDir, localesDir, rendererScript }) {
  const template = readText(path.join(runtimeDir, "agy-i18n-core.js"));
  const mainPairs = JSON.stringify(buildMainPairs(localesDir));
  const rendererPairs = JSON.stringify(Object.entries(buildRendererDict(localesDir)));
  const withMain = replaceOnce(template, "/*__AGCN_MAIN_DICT__*/[]", mainPairs, "core 主进程词条");
  const withRenderer = replaceOnce(withMain, "/*__AGCN_RENDERER_DICT__*/[]", rendererPairs, "core 渲染层词条");
  return replaceOnce(withRenderer, '/*__AGCN_RENDERER_SCRIPT__*/""', JSON.stringify(rendererScript), "core 主世界脚本");
}

export function buildPreloadSnippet(rendererScript = "") {
  // preload 运行在 sandbox 模式，不能 require 相对模块，故把主世界脚本字面量直接内联进 preload
  const scriptLiteral = JSON.stringify(String(rendererScript || ""));
  return [
    "",
    "// ---- agcn: L1/L3 注入装载（可逆补丁锚点，失败静默降级）----",
    ";(function () {",
    '  "use strict";',
    "  try {",
    `    var script = ${scriptLiteral};`,
    "    if (script) {",
    '      var electron = require("electron");',
    '      if (electron && electron.webFrame && typeof electron.webFrame.executeJavaScript === "function") {',
    "        var promise = electron.webFrame.executeJavaScript(script);",
    '        if (promise && typeof promise.catch === "function") promise.catch(function () {});',
    "      }",
    "    }",
    "  } catch (_) {}",
    "})();",
    "",
  ].join("\n");
}

export function buildPatchedAsar({ asarBuffer, parsed, runtimeDir, localesDir }) {
  const preload = readEntry(asarBuffer, parsed, "dist/preload.js");
  const preloadText = preload.toString("utf8");
  if (preloadText.includes("agcn: L1/L3 注入装载")) {
    throw incompatible("app.asar 已包含注入装载，拒绝重复补丁");
  }
  const rendererScript = buildRendererScript({ runtimeDir, localesDir });
  const coreScript = buildCoreScript({ runtimeDir, localesDir, rendererScript });
  const translatorScript = readText(path.join(runtimeDir, "translator.js"));
  return patchAsarBuffer(asarBuffer, parsed, {
    replace: {
      "dist/preload.js": Buffer.from(preloadText + buildPreloadSnippet(rendererScript), "utf8"),
    },
    add: {
      "dist/agy-i18n-translator.js": Buffer.from(translatorScript, "utf8"),
      "dist/agy-i18n-core.js": Buffer.from(coreScript, "utf8"),
    },
  });
}
