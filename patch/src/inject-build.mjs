// patch/src/inject-build.mjs v1.2.1
// 词库与运行时注入脚本构建：把分段子脚本内联为单段 RENDERER_SCRIPT，并生成补丁 asar 变更集。
// full 模式额外注入主进程壳层模块、锚点调用与定点字面量本地化；仅读取仓库本地词库与脚本，不加载任何远程资源。

import fs from "node:fs";
import path from "node:path";
import { patchAsarBuffer, readEntry } from "./asar.mjs";
import { incompatible } from "./errors.mjs";
import { applyMainLiterals } from "./main-literals.mjs";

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

export function buildTranslatorScript({ runtimeDir }) {
  const core = readText(path.join(runtimeDir, "translator.js"));
  const html = readText(path.join(runtimeDir, "translator-html.js"));
  return replaceOnce(core, "/*__AGCN_TRANSLATOR_HTML__*/", html, "translator HTML 支持");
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

export function buildMainShellScript({ runtimeDir, localesDir }) {
  const template = readText(path.join(runtimeDir, "agy-i18n-main.js"));
  const mainPairs = JSON.stringify(buildMainPairs(localesDir));
  return replaceOnce(template, "/*__AGCN_MAIN_PAIRS__*/[]", mainPairs, "main 壳层主进程词条");
}

function replaceUnique(text, anchor, replacement, label) {
  const parts = text.split(anchor);
  if (parts.length !== 2) throw incompatible(`主进程锚点缺失或重复：${label}`);
  return parts[0] + replacement + parts[1];
}

export function injectMainShell(mainText, anchors) {
  const early = anchors?.mainJsEarlyHook;
  const setup = anchors?.mainJsSetupCall;
  if (typeof early !== "string" || !early || typeof setup !== "string" || !setup) {
    throw incompatible("应用适配基线缺少主进程壳层注入锚点");
  }
  if (mainText.includes("agcn: L2 主进程壳层装载") || mainText.includes("agcn: L2 菜单本地化应用")) {
    throw incompatible("app.asar 主进程已包含壳层注入，拒绝重复补丁");
  }
  const earlyHook = `${early}\n// agcn: L2 主进程壳层装载（可逆补丁锚点，失败静默降级）\ntry { require("./agy-i18n-main.js").install(); } catch (_) {}`;
  const withEarly = replaceUnique(mainText, early, earlyHook, "主进程早期装载锚点");
  const setupIndex = withEarly.indexOf(setup);
  const lineStart = withEarly.lastIndexOf("\n", setupIndex) + 1;
  const indentMatch = /^[ \t]*/.exec(withEarly.slice(lineStart));
  const indent = indentMatch ? indentMatch[0] : "";
  const setupHook = `${setup}\n${indent}// agcn: L2 菜单本地化应用（幂等，失败静默降级）\n${indent}try { require("./agy-i18n-main.js").applyMenu(); } catch (_) {}`;
  return replaceUnique(withEarly, setup, setupHook, "主进程菜单调用锚点");
}

export function buildPatchedAsar({ asarBuffer, parsed, runtimeDir, localesDir, mode = "minimal", anchors }) {
  if (mode !== "minimal" && mode !== "full") throw incompatible(`不支持的安装模式：${mode}`);
  const preload = readEntry(asarBuffer, parsed, "dist/preload.js");
  const preloadText = preload.toString("utf8");
  if (preloadText.includes("agcn: L1/L3 注入装载")) {
    throw incompatible("app.asar 已包含注入装载，拒绝重复补丁");
  }
  const rendererScript = buildRendererScript({ runtimeDir, localesDir });
  const coreScript = buildCoreScript({ runtimeDir, localesDir, rendererScript });
  const translatorScript = buildTranslatorScript({ runtimeDir });
  const replace = {
    "dist/preload.js": Buffer.from(preloadText + buildPreloadSnippet(rendererScript), "utf8"),
  };
  const add = {
    "dist/agy-i18n-translator.js": Buffer.from(translatorScript, "utf8"),
    "dist/agy-i18n-core.js": Buffer.from(coreScript, "utf8"),
  };
  if (mode === "full") {
    const mainText = readEntry(asarBuffer, parsed, "dist/main.js").toString("utf8");
    replace["dist/main.js"] = Buffer.from(injectMainShell(mainText, anchors), "utf8");
    add["dist/agy-i18n-main.js"] = Buffer.from(buildMainShellScript({ runtimeDir, localesDir }), "utf8");
    add["dist/agy-i18n-main-menu.js"] = Buffer.from(readText(path.join(runtimeDir, "main-menu.js")), "utf8");
    add["dist/agy-i18n-main-shell.js"] = Buffer.from(readText(path.join(runtimeDir, "main-shell.js")), "utf8");
    applyMainLiterals({ asarBuffer, parsed, localesDir, replace });
  }
  return patchAsarBuffer(asarBuffer, parsed, { replace, add });
}
