// tests/full-menu.test.mjs v1.0.0
// full 模式主进程菜单与托盘合成测试（T-MENU-01～04、T-SHELL-04）：
// 中文标签、role/accelerator 保留、click 仍收到英文 label、异步追加翻译、异常降级与托盘提示。

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { createFakeElectron, createMainRuntime } from './helpers/main-runtime.mjs';

function defaultMenu(Menu) {
  return Menu.buildFromTemplate([
    {
      label: 'File',
      submenu: [
        { label: 'New Window', accelerator: 'CmdOrCtrl+Shift+N', click: () => {} },
        { role: 'quit', label: 'Quit Antigravity', accelerator: 'Alt+F4' },
      ],
    },
    { label: 'Edit', submenu: [{ role: 'undo', label: 'Undo', accelerator: 'CmdOrCtrl+Z' }] },
    { label: 'Help', submenu: [{ label: 'Docs', click: () => {} }] },
  ]);
}

describe('full 模式主进程菜单与托盘', () => {
  it('应用菜单重建为中文，保留 role/accelerator，点击仍向原处理器传英文 label（T-MENU-01/02）', () => {
    const fake = createFakeElectron();
    const { Menu } = fake.electron;
    let clickedLabel = null;
    const original = Menu.buildFromTemplate([
      {
        label: 'File',
        submenu: [
          { label: 'New Window', accelerator: 'CmdOrCtrl+Shift+N', click: (item) => { clickedLabel = item.label; } },
          { role: 'quit', label: 'Quit Antigravity', accelerator: 'Alt+F4' },
        ],
      },
      { label: 'Edit', submenu: [{ role: 'undo', label: 'Undo', accelerator: 'CmdOrCtrl+Z' }] },
      { label: 'Help', submenu: [{ label: 'Docs' }] },
    ]);
    Menu.setApplicationMenu(original);
    fake.log.setMenuCalls.length = 0;

    const runtime = createMainRuntime(fake.electron);
    assert.equal(runtime.entry.install(), true);
    assert.equal(runtime.entry.install(), true);
    runtime.entry.applyMenu();
    const active = Menu.getApplicationMenu();
    assert.notEqual(active, original);
    assert.equal(original.items[0].label, 'File');
    assert.deepEqual(active.items.map((item) => item.label), ['文件', '编辑', '帮助']);
    const fileItems = active.items[0].submenu.items;
    assert.deepEqual(fileItems.map((item) => item.label), ['新建窗口', '退出 Antigravity']);
    assert.equal(fileItems[0].accelerator, 'CmdOrCtrl+Shift+N');
    assert.equal(fileItems[1].role, 'quit');
    assert.equal(fileItems[1].accelerator, 'Alt+F4');
    assert.equal(active.items[1].submenu.items[0].role, 'undo');
    assert.equal(active.items[1].submenu.items[0].label, '撤销');
    assert.equal(active.items[1].submenu.items[0].accelerator, 'CmdOrCtrl+Z');
    fileItems[0].click(fileItems[0]);
    assert.equal(clickedLabel, 'New Window');
  });

  it('异步追加的 WSL 菜单项同样被翻译且无中英混杂（T-MENU-03）', () => {
    const fake = createFakeElectron();
    const { Menu } = fake.electron;
    const original = defaultMenu(Menu);
    const runtime = createMainRuntime(fake.electron);
    runtime.entry.install();
    Menu.setApplicationMenu(original);
    assert.equal(Menu.getApplicationMenu().items[0].label, '文件');

    const fileItem = original.items.find((item) => item.label === 'File');
    assert.ok(fileItem);
    fileItem.submenu.items.splice(1, 0, { label: 'Connect to WSL', submenu: [{ label: 'Ubuntu', type: 'checkbox', checked: true }] });
    fileItem.submenu.items.push({ label: 'Reopen Locally' });
    Menu.setApplicationMenu(original);

    const active = Menu.getApplicationMenu();
    assert.deepEqual(active.items[0].submenu.items.map((item) => item.label), [
      '新建窗口', '连接到 WSL', '退出 Antigravity', '在本地重新打开',
    ]);
    const wslSub = active.items[0].submenu.items[1];
    assert.equal(wslSub.submenu.items[0].label, 'Ubuntu');
    assert.equal(wslSub.submenu.items[0].type, 'checkbox');
    assert.equal(wslSub.submenu.items[0].checked, true);
  });

  it('Menu.buildFromTemplate 翻译托盘类模板并保留点击英文 label；重建异常时保留原菜单（T-MENU-04）', () => {
    const fake = createFakeElectron();
    const { Menu } = fake.electron;
    const runtime = createMainRuntime(fake.electron);
    runtime.entry.install();
    let seen = null;
    const built = Menu.buildFromTemplate([
      { label: 'Review in Hub', click: (item) => { seen = item.label; } },
      { label: 'Stop all desktop agents' },
      { id: 'running-agents', label: 'No agents running' },
      { role: 'copy', enabled: false },
      { label: 'Connection info…' },
    ]);
    assert.deepEqual(built.items.map((item) => item.label), [
      '在 Hub 中查看', '停止所有桌面端智能体', '没有正在运行的智能体', '复制', '连接信息…',
    ]);
    assert.equal(built.items[3].role, 'copy');
    assert.equal(built.items[3].enabled, false);
    built.items[0].click(built.items[0]);
    assert.equal(seen, 'Review in Hub');

    const bad = {};
    Object.defineProperty(bad, 'items', { get() { throw new Error('boom'); } });
    assert.doesNotThrow(() => Menu.setApplicationMenu(bad));
    assert.equal(fake.log.setMenuCalls.at(-1), bad);
    assert.equal(Menu.getApplicationMenu(), bad);
  });

  it('托盘提示与上下文菜单中文化，动态更新的计数标签再次同步（T-SHELL-04）', () => {
    const fake = createFakeElectron();
    const runtime = createMainRuntime(fake.electron);
    runtime.entry.install();
    const { Tray, Menu } = fake.electron;
    const tray = new Tray();
    tray.setToolTip('Antigravity (2 agents running)');
    assert.equal(tray.tip, 'Antigravity（2 个智能体运行中）');
    tray.setToolTip('Antigravity (1 agent running)');
    assert.equal(tray.tip, 'Antigravity（1 个智能体运行中）');
    tray.setToolTip('Antigravity (No agents running)');
    assert.equal(tray.tip, 'Antigravity（没有正在运行的智能体）');
    tray.setToolTip('Antigravity');
    assert.equal(tray.tip, 'Antigravity');

    const menu = new Menu([
      { id: 'running-agents', label: '0 agents running' },
      { label: 'Open Antigravity' },
      { label: 'Quit' },
      {
        label: 'Stop all desktop agents',
        submenu: new Menu([
          { label: 'Review in Hub', click: spyOf() },
          { label: 'Deny && Stop' },
        ]),
      },
    ]);
    let clicks = 0;
    function spyOf() {
      return () => { clicks += 1; };
    }
    tray.setContextMenu(menu);
    assert.equal(menu.items[0].label, '0 个智能体运行中');
    assert.equal(menu.items[1].label, '打开 Antigravity');
    assert.equal(menu.items[2].label, '退出');
    assert.equal(menu.items[3].label, '停止所有桌面端智能体');
    assert.equal(menu.items[3].submenu.items[0].label, '在 Hub 中查看');
    assert.equal(menu.items[3].submenu.items[1].label, '拒绝并停止');
    menu.items[0].label = '3 agents running';
    tray.setContextMenu(menu);
    assert.equal(menu.items[0].label, '3 个智能体运行中');
    menu.items[3].submenu.items[0].click();
    assert.equal(clicks, 1);
  });
});
