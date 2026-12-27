// tests/helpers/main-runtime.mjs v1.0.1
// 主进程壳层运行时测试夹具：模拟 Electron Menu/Tray/dialog/BrowserWindow/app 与模块加载器。
// 仅用于合成沙箱测试，不接触真实应用或安装目录。

import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import { fileURLToPath } from 'node:url';
import { buildMainShellScript, buildTranslatorScript } from '../../patch/src/inject-build.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const RUNTIME = path.join(ROOT, 'patch', 'runtime');
const LOCALES = path.join(ROOT, 'locales', 'zh-CN');

export function createFakeElectron() {
  const log = {
    setMenuCalls: [],
    tooltips: [],
    contextMenus: [],
    errorBoxes: [],
    messageBoxes: [],
    openDialogs: [],
    saveDialogs: [],
    listeners: {},
    existingContents: [],
  };
  let activeMenu = null;
  const buildItems = (template) => template.map((t) => {
    const item = { ...t };
    if (Array.isArray(t.submenu)) item.submenu = { items: buildItems(t.submenu) };
    return item;
  });
  class FakeMenu {
    constructor(items = []) {
      this.items = items;
    }
    static buildFromTemplate(template) {
      return new FakeMenu(buildItems(template));
    }
    static getApplicationMenu() {
      return activeMenu;
    }
    static setApplicationMenu(menu) {
      activeMenu = menu;
      log.setMenuCalls.push(menu);
    }
  }
  class FakeTray {
    constructor() {
      this.tip = null;
      this.menu = null;
    }
    setToolTip(text) {
      this.tip = text;
      log.tooltips.push(text);
    }
    setContextMenu(menu) {
      this.menu = menu;
      log.contextMenus.push(menu);
    }
  }
  class FakeBrowserWindow {
    constructor() {
      this.loaded = [];
    }
    loadURL(url, options) {
      this.loaded.push({ url, options });
    }
  }
  const record = (list, args) => {
    const holder = args.length >= 2 && args[0] && typeof args[0] === 'object' ? args[0] : null;
    const options = holder ? args[1] : args[0];
    list.push({ win: holder, options });
    return options;
  };
  const dialog = {
    showErrorBox(title, content) {
      log.errorBoxes.push({ title, content });
    },
    showMessageBox() {
      const options = record(log.messageBoxes, Array.from(arguments));
      return Promise.resolve({ response: options.defaultId ?? 0 });
    },
    showMessageBoxSync() {
      const options = record(log.messageBoxes, Array.from(arguments));
      return options.defaultId ?? 0;
    },
    showOpenDialog() {
      record(log.openDialogs, Array.from(arguments));
      return Promise.resolve({ canceled: false, filePaths: ['C:\\workspace'] });
    },
    showSaveDialog() {
      record(log.saveDialogs, Array.from(arguments));
      return Promise.resolve({ canceled: false, filePath: 'C:\\workspace\\out' });
    },
  };
  const app = {
    on(event, listener) {
      (log.listeners[event] ||= []).push(listener);
    },
    emit(event, ...args) {
      for (const listener of log.listeners[event] || []) listener(...args);
    },
    getName: () => 'Antigravity',
  };
  const webContents = {
    getAllWebContents: () => log.existingContents,
  };
  const electron = { Menu: FakeMenu, Tray: FakeTray, dialog, BrowserWindow: FakeBrowserWindow, app, webContents };
  return { electron, log, FakeMenu, FakeTray, FakeBrowserWindow };
}

export function createMainRuntime(electron) {
  const sources = {
    'agy-i18n-translator.js': buildTranslatorScript({ runtimeDir: RUNTIME }),
    'agy-i18n-main-menu.js': fs.readFileSync(path.join(RUNTIME, 'main-menu.js'), 'utf8'),
    'agy-i18n-main-shell.js': fs.readFileSync(path.join(RUNTIME, 'main-shell.js'), 'utf8'),
    'agy-i18n-main.js': buildMainShellScript({ runtimeDir: RUNTIME, localesDir: LOCALES }),
  };
  const cache = new Map();
  function load(name) {
    if (cache.has(name)) return cache.get(name).exports;
    if (!sources[name]) throw new Error(`缺少模块：${name}`);
    const module = { exports: {} };
    cache.set(name, module);
    const context = vm.createContext({
      require: (spec) => {
        if (spec === 'electron') return electron;
        if (spec.startsWith('./') && sources[spec.slice(2)]) return load(spec.slice(2));
        throw new Error(`不支持的 require：${spec}`);
      },
      module,
      exports: module.exports,
      Buffer,
      console,
    });
    vm.runInContext(sources[name], context, { filename: name });
    return module.exports;
  }
  return { load, entry: load('agy-i18n-main.js') };
}
