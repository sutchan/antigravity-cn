// tests/runtime-injection.test.mjs v1.0.2
// T-M4-01 无风险自动化部分：在合成 DOM/WebSocket 沙箱验证注入脚本行为与日志脱敏。
// 真实应用 CDP 断言（T-I18N/T-MENU/T-DOM 真实页面/T-SHELL）不在本文件模拟，保持「未验证」。

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { buildRendererScript } from '../patch/src/inject-build.mjs';
import { createNullLogger, createLogger } from '../patch/src/logger.mjs';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const runtimeDir = path.join(ROOT, 'patch', 'runtime');
const localesDir = path.join(ROOT, 'locales', 'zh-CN');

function makeEl(tag, attrs = {}) {
  const el = {
    nodeType: 1,
    tagName: tag.toUpperCase(),
    parentElement: null,
    attributes: { ...attrs },
    hasAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name); },
    getAttribute(name) { return this.hasAttribute(name) ? this.attributes[name] : null; },
    setAttribute(name, value) { this.attributes[name] = value; },
    childNodes: [],
  };
  for (const child of el.childNodes) child.parentElement = el;
  return el;
}

function makeText(value, parent) {
  return { nodeType: 3, nodeValue: value, parentElement: parent };
}

function makeDom(children) {
  const body = makeEl('body');
  body.childNodes = children.map((child) => {
    if (typeof child === 'string') return makeText(child, body);
    return child;
  });
  for (const child of body.childNodes) child.parentElement = body;
  const document = {
    body,
    documentElement: body,
    readyState: 'complete',
    addEventListener() {},
    createTreeWalker(root) {
      const nodes = [];
      const visit = (node) => {
        nodes.push(node);
        for (const c of node.childNodes || []) visit(c);
      };
      visit(root);
      let i = 0;
      return { nextNode: () => nodes[i++] || null };
    },
  };
  const observers = [];
  class MutationObserver {
    constructor(callback) { this.callback = callback; }
    observe(root, options) { observers.push({ root, options }); }
  }
  return { body, document, observers, NodeFilter: { SHOW_ELEMENT: 1, SHOW_TEXT: 4 }, MutationObserver };
}

function makeWebSocketEnv() {
  const instances = [];
  class NativeWS {
    constructor(url) {
      this.url = url;
      this.nativeListeners = [];
      instances.push(this);
    }
    addEventListener(type, fn) { if (type === 'message') this.nativeListeners.push(fn); }
    removeEventListener() {}
  }
  NativeWS.CONNECTING = 0;
  NativeWS.OPEN = 1;
  NativeWS.CLOSING = 2;
  NativeWS.CLOSED = 3;
  return { NativeWS, instances };
}

function createSandbox(dom, wsEnv) {
  const win = {
    WebSocket: wsEnv.NativeWS,
    addEventListener() {},
    MessageEvent: class MessageEvent {
      constructor(type, init) { this.type = type; this.data = init.data; this.origin = init.origin; }
    },
    setTimeout,
  };
  const sandbox = {
    ...dom,
    window: win,
    document: dom.document,
    MessageEvent: win.MessageEvent,
    URL,
    setTimeout,
    console,
  };
  vm.createContext(sandbox);
  return sandbox;
}

describe('注入脚本无风险沙箱验证', () => {
  it('GetMendelFlags 帧补入 enable-i18n 且不开启 devMode', () => {
    const wsEnv = makeWebSocketEnv();
    const sandbox = createSandbox(makeDom([]), wsEnv);
    vm.runInContext(buildRendererScript({ runtimeDir, localesDir }), sandbox);
    const ws = new sandbox.window.WebSocket('ws://127.0.0.1:1234/connect-websocket');
    let received = null;
    ws.onmessage = (evt) => { received = evt.data; };
    const frame = JSON.stringify({ type: 'data', payload: { experimentConfig: { experiments: [] } } });
    ws.nativeListeners[0]({ data: frame });
    const msg = JSON.parse(received);
    assert.ok(msg.payload.experimentConfig.experiments.some((e) => e.keyString === 'enable-i18n' && e.disabled === false));
    assert.ok(!JSON.stringify(msg).includes('devMode'));
    assert.equal(sandbox.window.__agyI18nExperimentHook, true);
  });

  it('远端 WebSocket 保持原生实例且不被注入实验项', () => {
    const wsEnv = makeWebSocketEnv();
    const sandbox = createSandbox(makeDom([]), wsEnv);
    vm.runInContext(buildRendererScript({ runtimeDir, localesDir }), sandbox);
    const frame = JSON.stringify({ type: 'data', payload: { experimentConfig: { experiments: [] } } });
    for (const url of ['wss://example.com/connect-websocket', 'ws://192.168.1.10:1234/connect-websocket']) {
      const ws = new sandbox.window.WebSocket(url);
      assert.equal(ws instanceof wsEnv.NativeWS, true);
      assert.equal(ws.constructor, wsEnv.NativeWS);
      assert.equal(ws.onmessage, undefined);
      // 未被包装：无额外 message 拦截器，也无自定义 onmessage 属性描述符
      assert.equal(ws.nativeListeners.length, 0);
      assert.equal(Object.getOwnPropertyDescriptor(ws, 'onmessage'), undefined);
    }
    for (const url of ['ws://localhost:1234/connect-websocket', 'ws://[::1]:1234/connect-websocket']) {
      const ws = new sandbox.window.WebSocket(url);
      let received = null;
      ws.onmessage = (evt) => { received = evt.data; };
      ws.nativeListeners[0]({ data: frame });
      assert.ok(JSON.parse(received).payload.experimentConfig.experiments.some((e) => e.keyString === 'enable-i18n'));
    }
    assert.equal(sandbox.window.__agyI18nExperimentHook, true);
  });

  it('DOM 翻译保留空白、替换属性、跳过标记标签', () => {
    const wsEnv = makeWebSocketEnv();
    const p = makeEl('p');
    p.childNodes = [makeText('  System Settings  ', p)];
    const input = makeEl('input', { placeholder: 'System Settings', title: 'System Settings' });
    const skipped = makeEl('div', { 'data-agy-i18n-skip': '' });
    skipped.childNodes = [makeText('System Settings', skipped)];
    const code = makeEl('code');
    code.childNodes = [makeText('System Settings', code)];
    const dom = makeDom([p, input, skipped, code]);
    const sandbox = createSandbox(dom, wsEnv);
    vm.runInContext(buildRendererScript({ runtimeDir, localesDir }), sandbox);
    assert.equal(p.childNodes[0].nodeValue, '  系统设置  ');
    assert.equal(input.getAttribute('placeholder'), '系统设置');
    assert.equal(input.getAttribute('title'), '系统设置');
    assert.equal(skipped.childNodes[0].nodeValue, 'System Settings');
    assert.equal(code.childNodes[0].nodeValue, 'System Settings');
    assert.equal(sandbox.window.__agyI18nDomHook, true);
    assert.equal(dom.observers[0].options.attributeFilter.join(','), 'placeholder,title,aria-label,alt');
  });

  it('日志脱敏并去掉控制字符与换行', () => {
    const lines = [];
    const logger = createLogger(null, { sink: (line) => lines.push(line) });
    logger.info('install', 'token=abc\r\n\t shattered', { sha256: 'deadbeef' });
    assert.equal(lines.length, 1);
    assert.doesNotMatch(lines[0], /[\r\n\t]/);
    assert.doesNotMatch(lines[0], /token=abc/);
    assert.match(lines[0], /token=\[redacted\]/);
    assert.match(lines[0], /"sha256":"deadbeef"/);
    assert.doesNotThrow(() => createNullLogger().error('x', 'y'));
  });
});
