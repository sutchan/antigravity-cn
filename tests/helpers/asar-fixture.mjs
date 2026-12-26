// tests/helpers/asar-fixture.mjs v1.0.0
// full 模式合成 app.asar 夹具：含主进程锚点与字面量本地化目标文件，仅用于测试，不来自官方应用源码。

import { createAsarBuffer } from '../../patch/src/asar.mjs';

export const ANCHORS = {
  mainJsSetupCall: 'setupApplicationMenu)(url);',
  mainJsEarlyHook: 'const electron_1 = require("electron");',
};

export const MAIN_TEMPLATE = [
  '"use strict";',
  'const electron_1 = require("electron");',
  'function setupApplicationMenu(url) {',
  '    (0, menu_1.setupApplicationMenu)(url);',
  '}',
  '',
].join('\n');

export const COMPUTER_TRAY_FIXTURE = [
  '"use strict";',
  'const electron_1 = require("electron");',
  'function notify(row) {',
  '  return new electron_1.Notification({',
  "    title: row.status === 'needs_confirmation' ? 'An agent needs your confirmation' : 'An agent needs your permission',",
  '    body: row.label,',
  '  });',
  '}',
  'module.exports = { notify };',
  '',
].join('\n');

export const DESKTOP_TRAY_FIXTURE = [
  '"use strict";',
  'const STATUS_TEXT = {',
  "  needs_confirmation: 'Needs confirmation',",
  "  needs_permission: 'Needs permission',",
  '  in_control: "You\'re in control",',
  "  working: 'Working',",
  '};',
  'function rowHeader(r) { return `${r.label} · ${STATUS_TEXT[r.status]}`; }',
  'module.exports = { STATUS_TEXT, rowHeader };',
  '',
].join('\n');

export function makeAsar(version, mainText = MAIN_TEMPLATE, extra = {}) {
  return createAsarBuffer({
    'package.json': Buffer.from(JSON.stringify({ name: 'antigravity', version })),
    'dist/preload.js': Buffer.from('const { webFrame } = require("electron");\n'),
    'dist/main.js': Buffer.from(mainText),
    'dist/computer/computerTray.js': Buffer.from(COMPUTER_TRAY_FIXTURE),
    'dist/computer/desktopTrayController.js': Buffer.from(DESKTOP_TRAY_FIXTURE),
    ...extra,
  });
}
