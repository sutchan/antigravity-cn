"use strict";
// patch/runtime/agy-i18n-main.js v1.0.0（构建模板；注入为 dist/agy-i18n-main.js）
// 主进程壳层本地化入口（full 模式）：装载菜单/托盘与对话框/辅助页面钩子。
// 全量 try/catch 隔离，任何失败静默降级并保留官方英文行为；不加载任何远程资源。

var translator = require("./agy-i18n-translator.js");
var MAIN_PAIRS = /*__AGCN_MAIN_PAIRS__*/[];
var tr = translator.createTranslator(MAIN_PAIRS);
var menuHooks = require("./agy-i18n-main-menu.js")(tr);
var shellHooks = require("./agy-i18n-main-shell.js")(tr, translator);
var INSTALLED = false;

function install() {
  if (INSTALLED) return true;
  var electron;
  try {
    electron = require("electron");
  } catch (_) {
    return false;
  }
  INSTALLED = true;
  try {
    menuHooks.patchMenu(electron.Menu);
  } catch (_) {}
  try {
    menuHooks.patchTray(electron.Tray);
  } catch (_) {}
  try {
    shellHooks.patchDialog(electron.dialog);
  } catch (_) {}
  try {
    shellHooks.patchPages(electron);
  } catch (_) {}
  return true;
}

function applyMenu() {
  try {
    var electron = require("electron");
    var Menu = electron && electron.Menu;
    if (!Menu || typeof Menu.getApplicationMenu !== "function") return;
    menuHooks.applyApplicationMenu(Menu, Menu.getApplicationMenu());
  } catch (_) {}
}

module.exports = {
  install: install,
  applyMenu: applyMenu,
  translateText: function (text) {
    return typeof text === "string" ? tr.translateText(text) : text;
  },
  translateTooltip: function (text) {
    return typeof text === "string" ? tr.translateTooltip(text) : text;
  },
  stats: { mainEntries: MAIN_PAIRS.length },
};
