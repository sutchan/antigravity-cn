"use strict";
// runtime/main-menu.js v2.0.4
// 主进程应用菜单与托盘钩子：按词库翻译 label/sublabel 并在必要时重建菜单。
// 保留 role/type/id/accelerator/enabled/visible/checked 与 click 行为；
// 已翻译的菜单项点击时仍向原 click 传入英文 label，避免 updater 等按英文 label 查找的逻辑失效。

module.exports = function createMenuHooks(tr) {
  var ROLE_LABELS = {
    undo: "Undo", redo: "Redo", cut: "Cut", copy: "Copy", paste: "Paste",
    pasteandmatchstyle: "Paste and Match Style", delete: "Delete", selectall: "Select All",
    reload: "Reload", forcereload: "Force Reload", toggledevtools: "Toggle Developer Tools",
    resetzoom: "Actual Size", zoomin: "Zoom In", zoomout: "Zoom Out",
    togglefullscreen: "Toggle Full Screen", minimize: "Minimize", zoom: "Zoom", close: "Close",
    quit: "Quit",
  };
  function roleZh(role) {
    if (typeof role !== "string") return null;
    var en = ROLE_LABELS[role.toLowerCase()];
    if (!en) return null;
    var zh = tr.translateText(en);
    return zh !== en ? zh : null;
  }

  function wrapClick(click, originalLabel) {
    if (typeof click !== "function" || click.__agcnLabel !== undefined) return click;
    // 直接临时换回英文 label 再恢复，避免 Proxy 包装 Electron 原生 MenuItem 触发 getter Illegal invocation
    var wrapped = function (menuItem, browserWindow, event) {
      var restorable = false, previous = null;
      try {
        if (menuItem && typeof menuItem === "object") {
          previous = menuItem.label;
          menuItem.label = originalLabel;
          restorable = true;
        }
      } catch (_) {
        restorable = false;
      }
      try {
        return click.call(this, menuItem, browserWindow, event);
      } finally {
        if (restorable) {
          try {
            menuItem.label = previous;
          } catch (_) {}
        }
      }
    };
    wrapped.__agcnLabel = originalLabel;
    return wrapped;
  }
  function translateTemplate(items) {
    var changed = false;
    var out = items.map(function (item) {
      if (!item || typeof item !== "object") return item;
      var copy = {};
      var keys = Object.keys(item);
      for (var i = 0; i < keys.length; i += 1) copy[keys[i]] = item[keys[i]];
      if (typeof copy.label === "string") {
        var en = copy.label;
        var zh = tr.translateText(en);
        if (zh !== en) {
          copy.label = zh;
          copy.click = wrapClick(copy.click, en);
          changed = true;
        }
      } else if (typeof copy.role === "string") {
        var zhRole = roleZh(copy.role);
        if (zhRole) {
          copy.label = zhRole;
          changed = true;
        }
      }
      if (typeof copy.sublabel === "string") {
        var translatedSublabel = tr.translateText(copy.sublabel);
        if (translatedSublabel !== copy.sublabel) {
          copy.sublabel = translatedSublabel;
          changed = true;
        }
      }
      if (Array.isArray(copy.submenu)) {
        var sub = translateTemplate(copy.submenu);
        copy.submenu = sub.items;
        changed = changed || sub.changed;
      }
      return copy;
    });
    return { items: out, changed: changed };
  }
  function itemToTemplate(item) {
    if (!item || typeof item !== "object") return null;
    var t = {};
    var names = ["role", "type", "label", "sublabel", "toolTip", "accelerator", "icon", "enabled", "visible", "checked", "id", "click", "registerAccelerator"];
    for (var i = 0; i < names.length; i += 1) {
      if (item[names[i]] !== undefined) t[names[i]] = item[names[i]];
    }
    if (item.submenu && Array.isArray(item.submenu.items)) {
      t.submenu = item.submenu.items.map(itemToTemplate).filter(Boolean);
    } else if (Array.isArray(item.submenu)) {
      t.submenu = item.submenu.map(itemToTemplate).filter(Boolean);
    }
    return t;
  }

  function applyApplicationMenu(Menu, current) {
    if (Menu && current && typeof Menu.setApplicationMenu === "function" && typeof Menu.getApplicationMenu === "function") {
      Menu.setApplicationMenu(current);
    }
  }

  function patchMenu(Menu) {
    if (!Menu || typeof Menu.buildFromTemplate !== "function" || typeof Menu.setApplicationMenu !== "function") return;
    var origBuild = Menu.buildFromTemplate;
    var origSet = Menu.setApplicationMenu;
    var rebuilding = false;
    Menu.buildFromTemplate = function (template) {
      try {
        if (Array.isArray(template)) {
          var out = translateTemplate(template);
          if (out.changed) return origBuild.call(this, out.items);
        }
      } catch (_) {}
      return origBuild.apply(this, arguments);
    };
    Menu.setApplicationMenu = function (menu) {
      if (rebuilding) return origSet.apply(this, arguments);
      rebuilding = true;
      try {
        var items = menu && Array.isArray(menu.items) ? menu.items.map(itemToTemplate).filter(Boolean) : [];
        if (items.length === 0) return origSet.apply(this, arguments);
        var out = translateTemplate(items);
        if (!out.changed) return origSet.call(this, menu);
        var rebuilt = null;
        try {
          rebuilt = origBuild.call(this, out.items);
        } catch (_) {
          rebuilt = null;
        }
        return origSet.call(this, rebuilt || menu);
      } catch (_) {
        return origSet.apply(this, arguments);
      } finally {
        rebuilding = false;
      }
    };
  }

  function localizeMenuItems(menu) {
    if (!menu || !Array.isArray(menu.items)) return;
    for (var i = 0; i < menu.items.length; i += 1) {
      var item = menu.items[i];
      if (!item || typeof item !== "object") continue;
      if (typeof item.label === "string") {
        var en = item.label;
        var zh = tr.translateText(en);
        if (zh !== en) {
          item.label = zh;
          try {
            item.click = wrapClick(item.click, en);
          } catch (_) {}
        }
      } else if (typeof item.role === "string") {
        var zhRole = roleZh(item.role);
        if (zhRole) item.label = zhRole;
      }
      if (typeof item.sublabel === "string") item.sublabel = tr.translateText(item.sublabel);
      if (item.submenu) localizeMenuItems(item.submenu);
    }
  }

  function patchTray(Tray) {
    if (!Tray || !Tray.prototype) return;
    var proto = Tray.prototype;
    var origTip = proto.setToolTip;
    if (typeof origTip === "function" && !origTip.__agcn) {
      var setTip = function (text) {
        try {
          // 非字符串入参原样透传，避免 undefined/null 被 String() 变成 "undefined"/"null"
          if (typeof text !== "string") return origTip.apply(this, arguments);
          return origTip.call(this, tr.translateTooltip(text));
        } catch (_) {
          return origTip.apply(this, arguments);
        }
      };
      setTip.__agcn = true;
      proto.setToolTip = setTip;
    }
    var origCtx = proto.setContextMenu;
    if (typeof origCtx === "function" && !origCtx.__agcn) {
      var setCtx = function () {
        try {
          localizeMenuItems(arguments[0]);
        } catch (_) {}
        return origCtx.apply(this, arguments);
      };
      setCtx.__agcn = true;
      proto.setContextMenu = setCtx;
    }
  }

  return {
    patchMenu: patchMenu,
    patchTray: patchTray,
    applyApplicationMenu: applyApplicationMenu,
    localizeMenuItems: localizeMenuItems,
  };
};
