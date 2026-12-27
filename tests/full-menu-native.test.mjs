// tests/full-menu-native.test.mjs v1.0.0
// full 模式原生对象边界回归：受检 MenuItem getter/setter 不被跨 receiver 调用、点击后恢复中文标签、托盘提示非字符串透传。

import assert from 'node:assert/strict';
import { describe, it } from 'node:test';
import { createFakeElectron, createMainRuntime } from './helpers/main-runtime.mjs';

function makeCheckedLabelItem(initialLabel) {
  const storage = { label: initialLabel };
  const item = { id: 'native-item' };
  Object.defineProperty(item, 'label', {
    enumerable: true,
    configurable: true,
    get() {
      if (this !== item) throw new TypeError('Illegal invocation');
      return storage.label;
    },
    set(value) {
      if (this !== item) throw new TypeError('Illegal invocation');
      storage.label = value;
    },
  });
  return item;
}

describe('full 模式原生对象边界', () => {
  it('原生 MenuItem 受检 getter/setter 下不触发 Illegal invocation，点击后恢复中文标签', () => {
    const runtime = createMainRuntime(createFakeElectron().electron);
    const createMenuHooks = runtime.load('agy-i18n-main-menu.js');
    const translator = runtime.load('agy-i18n-translator.js');
    const hooks = createMenuHooks(translator.createTranslator([['New Window', '新建窗口'], ['Quit', '退出']]));

    const item = makeCheckedLabelItem('New Window');
    let seen = null;
    item.click = (target) => { seen = target.label; };
    hooks.localizeMenuItems({ items: [item] });
    assert.equal(item.label, '新建窗口');
    item.click(item);
    assert.equal(seen, 'New Window');
    assert.equal(item.label, '新建窗口');

    const throwing = makeCheckedLabelItem('Quit');
    throwing.click = () => { throw new Error('click boom'); };
    hooks.localizeMenuItems({ items: [throwing] });
    assert.equal(throwing.label, '退出');
    assert.throws(() => throwing.click(throwing), /click boom/);
    assert.equal(throwing.label, '退出');
  });

  it('托盘 setToolTip 对非字符串入参原样透传，不产生 "undefined"/"null"', () => {
    const fake = createFakeElectron();
    const runtime = createMainRuntime(fake.electron);
    runtime.entry.install();
    const tray = new fake.electron.Tray();
    tray.setToolTip(undefined);
    assert.equal(tray.tip, undefined);
    tray.setToolTip(null);
    assert.equal(tray.tip, null);
    tray.setToolTip('Antigravity (1 agent running)');
    assert.equal(tray.tip, 'Antigravity（1 个智能体运行中）');
  });
});
