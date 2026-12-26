"use strict";
// patch/runtime/agy-i18n-core.js v1.0.1（构建模板；注入为 dist/agy-i18n-core.js）
// patcher 会替换两处标记：主进程词条对、渲染层词典与主世界脚本字符串。
// 主世界脚本由 renderer.js 入口内联 renderer-flags.js 与 renderer-dom.js 两段子脚本生成，
// 经 preload 的 webFrame.executeJavaScript 注入主世界；不加载任何远程资源。

var translator = require("./agy-i18n-translator.js");

var MAIN_PAIRS = /*__AGCN_MAIN_DICT__*/[];
var RENDERER_PAIRS = /*__AGCN_RENDERER_DICT__*/[];
var RENDERER_SCRIPT = /*__AGCN_RENDERER_SCRIPT__*/"";

var mainTranslator = translator.createTranslator(MAIN_PAIRS);
var localTranslator = translator.createTranslator(RENDERER_PAIRS);

module.exports = {
  translator: mainTranslator,
  rendererTranslator: localTranslator,
  rendererScript: RENDERER_SCRIPT,
  stats: {
    mainEntries: MAIN_PAIRS.length,
    rendererEntries: RENDERER_PAIRS.length,
    rendererScriptBytes: RENDERER_SCRIPT.length,
  },
};
