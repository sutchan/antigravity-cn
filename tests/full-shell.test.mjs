// tests/full-shell.test.mjs v1.1.0
// full 模式主进程对话框与辅助页面合成测试（T-SHELL-01/02/03/05）：
// 退出确认、更新提示、启动错误、文件对话框、系统对话框模板与 data: HTML 页面翻译。

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { createFakeElectron, createMainRuntime } from './helpers/main-runtime.mjs';

const DATA_PREFIX = 'data:text/html;charset=utf-8,';
const dataUrl = (html) => DATA_PREFIX + encodeURIComponent(html);
const decode = (url) => {
  assert.ok(url.startsWith(DATA_PREFIX), url.slice(0, 40));
  return decodeURIComponent(url.slice(DATA_PREFIX.length));
};

describe('full 模式主进程对话框', () => {
  it('退出确认/更新提示/启动错误/系统文件对话框翻译且保留结构语义（T-SHELL-01/02/03）', async () => {
    const fake = createFakeElectron();
    const runtime = createMainRuntime(fake.electron);
    runtime.entry.install();
    const { dialog } = fake.electron;
    const win = { id: 'win' };
    const quitOptions = {
      type: 'question',
      buttons: ['Cancel', 'Quit'],
      defaultId: 1,
      cancelId: 0,
      title: 'Confirm Quit',
      message: 'Are you sure you want to quit?',
      detail: 'There may be agents or background tasks running.',
    };
    const result = await dialog.showMessageBox(win, quitOptions);
    assert.equal(result.response, 1);
    const rec = fake.log.messageBoxes.at(-1);
    assert.equal(rec.win, win);
    assert.equal(rec.options.type, 'question');
    assert.equal(rec.options.title, '确认退出');
    assert.equal(rec.options.message, '确定要退出吗？');
    assert.equal(rec.options.detail, '可能有智能体或后台任务正在运行。');
    assert.deepEqual(rec.options.buttons, ['取消', '退出']);
    assert.equal(rec.options.defaultId, 1);
    assert.equal(rec.options.cancelId, 0);
    assert.equal(quitOptions.title, 'Confirm Quit');

    await dialog.showMessageBox({ type: 'info', title: 'Check for Updates', message: 'No updates available', buttons: ['OK'] });
    const info = fake.log.messageBoxes.at(-1).options;
    assert.equal(info.title, '检查更新');
    assert.equal(info.message, '没有可用的更新');
    assert.deepEqual(info.buttons, ['确定']);

    dialog.showMessageBoxSync(win, {
      type: 'warning',
      title: 'WSL distro not found',
      message: 'The WSL distro "Ubuntu" is no longer installed.',
      detail: 'Antigravity opened on Windows instead.',
      buttons: ['OK'],
    });
    const wsl = fake.log.messageBoxes.at(-1).options;
    assert.equal(wsl.title, '未找到 WSL 发行版');
    assert.equal(wsl.message, 'WSL 发行版“Ubuntu”已不再安装。');
    assert.equal(wsl.detail, 'Antigravity 改为在 Windows 上打开。');

    dialog.showErrorBox(
      'Binary not found',
      'language_server binary not found at:\nC:\\ag\\language_server.exe\n\nPlease build set a valid location.',
    );
    const binErr = fake.log.errorBoxes.at(-1);
    assert.equal(binErr.title, '未找到二进制文件');
    assert.equal(binErr.content, '未找到 language_server 二进制文件，路径：\nC:\\ag\\language_server.exe\n\n请构建应用或设置有效的位置。');

    dialog.showErrorBox('WSL setup failed', 'Failed to install the server into WSL distro "Ubuntu":\npermission denied');
    const wslErr = fake.log.errorBoxes.at(-1);
    assert.equal(wslErr.title, 'WSL 设置失败');
    assert.equal(wslErr.content, '无法将服务器安装到 WSL 发行版“Ubuntu”：\npermission denied');

    dialog.showErrorBox('Startup failed', 'listen EADDRINUSE: address already in use 127.0.0.1:9000');
    assert.equal(fake.log.errorBoxes.at(-1).title, '启动失败');
    assert.equal(fake.log.errorBoxes.at(-1).content, 'listen EADDRINUSE: address already in use 127.0.0.1:9000');

    await dialog.showOpenDialog(win, {
      title: 'Open workspace',
      properties: ['openDirectory', 'createDirectory'],
      defaultPath: 'C:\\w',
    });
    const openRec = fake.log.openDialogs.at(-1).options;
    assert.equal(openRec.title, '打开工作区');
    assert.deepEqual(openRec.properties, ['openDirectory', 'createDirectory']);
    assert.equal(openRec.defaultPath, 'C:\\w');
    await dialog.showSaveDialog({ title: 'Select Download Folder', defaultPath: 'C:\\d' });
    assert.equal(fake.log.saveDialogs.at(-1).options.title, '选择下载文件夹');
  });
});

describe('full 模式辅助页面', () => {
  it('BrowserWindow.loadURL 翻译向导 HTML 并写入 lang=zh-CN，样式与脚本不动（T-SHELL-05）', () => {
    const fake = createFakeElectron();
    const runtime = createMainRuntime(fake.electron);
    runtime.entry.install();
    const wizard = [
      '<!DOCTYPE html><html lang="en"><head><title>Welcome to Antigravity</title><style>.x{color:red}</style></head><body>',
      '<div>Setting up…</div><h1>Welcome to the new Antigravity!</h1>',
      "<p>Antigravity has been redesigned to put agents first with new capabilities. If you'd still like a code editor, you can download it as a separate app named <b>Antigravity IDE</b>.</p>",
      '<img alt="Antigravity Icon"><button id="go">Explore the new Antigravity</button>',
      '<script>const title = "Welcome to Antigravity";</script></body></html>',
    ].join('');
    const { BrowserWindow } = fake.electron;
    const bw = new BrowserWindow();
    bw.loadURL(dataUrl(wizard), { focus: true });
    assert.equal(bw.loaded.length, 1);
    assert.deepEqual(bw.loaded[0].options, { focus: true });
    const out = decode(bw.loaded[0].url);
    assert.ok(out.includes('<html lang="zh-CN">'));
    assert.ok(out.includes('<title>欢迎使用 Antigravity</title>'));
    assert.ok(out.includes('正在设置…'));
    assert.ok(out.includes('欢迎使用新版 Antigravity！'));
    assert.ok(out.includes('Antigravity 经过重新设计，以智能体为核心并带来全新功能。如果您仍需要代码编辑器，可以下载名为 <b>Antigravity IDE</b> 的独立应用。'));
    assert.ok(out.includes('alt="Antigravity 图标"'));
    assert.ok(out.includes('探索新版 Antigravity'));
    assert.ok(out.includes('.x{color:red}'));
    assert.ok(out.includes('const title = "Welcome to Antigravity";'));
  });

  it('web-contents-created 与已有 contents 的 data URL 翻译断连页/加载遮罩，普通 URL 不改（T-SHELL-05）', () => {
    const fake = createFakeElectron();
    const existing = {
      loaded: [],
      scripts: [],
      loadURL(url) { this.loaded.push(url); },
      executeJavaScript(code) { this.scripts.push(code); return Promise.resolve(); },
    };
    fake.log.existingContents.push(existing);
    const runtime = createMainRuntime(fake.electron);
    runtime.entry.install();
    const live = { loaded: [], loadURL(url) { this.loaded.push(url); } };
    fake.electron.app.emit('web-contents-created', {}, live);

    const disconnected = [
      '<!DOCTYPE html><html lang="en"><head><title>Disconnected</title></head><body>',
      '<h1>Disconnected from my-host</h1><p>Agents keep running on my-host.</p>',
      '<a class="button" aria-label="Stop Server">Stop Server</a><button title="Reconnect">Reconnect</button>',
      '</body></html>',
    ].join('');
    live.loadURL(dataUrl(disconnected));
    const out = decode(live.loaded[0]);
    assert.ok(out.includes('<html lang="zh-CN">'));
    assert.ok(out.includes('<title>已断开连接</title>'));
    assert.ok(out.includes('<h1>已断开与 my-host 的连接</h1>'));
    assert.ok(out.includes('<p>智能体仍在 my-host 上运行。</p>'));
    assert.ok(out.includes('aria-label="停止服务器"'));
    assert.ok(out.includes('>停止服务器</a>'));
    assert.ok(out.includes('title="重新连接"'));
    assert.ok(out.includes('>重新连接</button>'));

    const loading = '<!DOCTYPE html><html><head><style>body{margin:0}</style></head><body><div class="controls"><a title="Minimize" aria-label="Minimize"></a><a title="Maximize"></a><a title="Close"></a></div></body></html>';
    existing.loadURL(dataUrl(loading));
    const loadingOut = decode(existing.loaded[0]);
    assert.ok(loadingOut.includes('<html lang="zh-CN">'));
    assert.ok(loadingOut.includes('title="最小化" aria-label="最小化"'));
    assert.ok(loadingOut.includes('title="最大化"'));
    assert.ok(loadingOut.includes('title="关闭"'));
    assert.ok(loadingOut.includes('body{margin:0}'));

    live.loadURL('https://example.com/page');
    assert.equal(live.loaded.at(-1), 'https://example.com/page');
    existing.loadURL('https://agy-loading.invalid/minimize?token=abc');
    assert.equal(existing.loaded.at(-1), 'https://agy-loading.invalid/minimize?token=abc');

    existing.executeJavaScript('document.getElementById(\'status\').textContent = "Downloading the Antigravity binary…"');
    existing.executeJavaScript('document.getElementById("status").textContent = "Installing into Ubuntu…";');
    existing.executeJavaScript('document.getElementById("status").textContent = "Custom status"');
    existing.executeJavaScript('console.log("status")');
    assert.equal(existing.scripts[0], 'document.getElementById(\'status\').textContent = "正在下载 Antigravity 二进制文件…"');
    assert.equal(existing.scripts[1], 'document.getElementById("status").textContent = "正在安装到 Ubuntu…";');
    assert.equal(existing.scripts[2], 'document.getElementById("status").textContent = "Custom status"');
    assert.equal(existing.scripts[3], 'console.log("status")');
  });
});
