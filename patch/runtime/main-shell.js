"use strict";
// patch/runtime/main-shell.js v1.1.0
// 主进程系统对话框与辅助页面钩子：翻译 title/message/detail/buttonLabel/buttons，
// 对 data:text/html 辅助页面（向导、加载遮罩、断连页等）按词库翻译并写入 lang="zh-CN"，
// 并翻译预配浮层通过 executeJavaScript 写入的动态状态文本。

module.exports = function createShellHooks(tr, translator) {
  function translateOptions(options) {
    if (!options || typeof options !== "object") return options;
    var copy = {};
    var keys = Object.keys(options);
    for (var i = 0; i < keys.length; i += 1) copy[keys[i]] = options[keys[i]];
    var textKeys = ["title", "message", "detail", "buttonLabel"];
    for (var j = 0; j < textKeys.length; j += 1) {
      var key = textKeys[j];
      if (typeof copy[key] === "string") copy[key] = tr.translateText(copy[key]);
    }
    if (Array.isArray(copy.buttons)) {
      copy.buttons = copy.buttons.map(function (label) {
        return typeof label === "string" ? tr.translateText(label) : label;
      });
    }
    return copy;
  }

  function wrapDialog(dialog, name, transform) {
    var orig = dialog[name];
    if (typeof orig !== "function" || orig.__agcn) return;
    var wrapped = function () {
      var args = Array.prototype.slice.call(arguments);
      try {
        args = transform(args);
      } catch (_) {
        args = Array.prototype.slice.call(arguments);
      }
      return orig.apply(this, args);
    };
    wrapped.__agcn = true;
    dialog[name] = wrapped;
  }

  function patchDialog(dialog) {
    if (!dialog) return;
    wrapDialog(dialog, "showErrorBox", function (args) {
      if (typeof args[0] === "string") args[0] = tr.translateText(args[0]);
      if (typeof args[1] === "string") args[1] = tr.translateText(args[1]);
      return args;
    });
    ["showMessageBox", "showMessageBoxSync", "showOpenDialog", "showSaveDialog"].forEach(function (name) {
      wrapDialog(dialog, name, function (args) {
        if (args.length === 1 && args[0] && typeof args[0] === "object") args[0] = translateOptions(args[0]);
        else if (args.length >= 2 && args[1] && typeof args[1] === "object") args[1] = translateOptions(args[1]);
        return args;
      });
    });
  }

  var STATUS_ASSIGN_RE = /^(\s*document\.getElementById\(['"]status['"]\)\.textContent\s*=\s*)("(?:[^"\\]|\\.)*")(\s*;?\s*)$/;

  function translateStatusCode(code) {
    if (typeof code !== "string") return code;
    var match = STATUS_ASSIGN_RE.exec(code);
    if (!match) return code;
    try {
      var raw = JSON.parse(match[2]);
      if (typeof raw !== "string") return code;
      var zh = tr.translateText(raw);
      if (zh === raw) return code;
      return match[1] + JSON.stringify(zh) + match[3];
    } catch (_) {
      return code;
    }
  }

  function wrapExecuteJavaScript(target) {
    if (!target || typeof target.executeJavaScript !== "function" || target.__agcnExec) return;
    var orig = target.executeJavaScript;
    var wrapped = function (code) {
      try {
        var next = translateStatusCode(code);
        if (next !== code) {
          var args = Array.prototype.slice.call(arguments);
          args[0] = next;
          return orig.apply(this, args);
        }
      } catch (_) {}
      return orig.apply(this, arguments);
    };
    wrapped.__agcn = true;
    target.executeJavaScript = wrapped;
    target.__agcnExec = true;
  }

  function wrapLoadUrl(target) {
    wrapExecuteJavaScript(target);
    if (!target || typeof target.loadURL !== "function" || target.__agcnLoadUrl) return;
    var orig = target.loadURL;
    var wrapped = function (url) {
      try {
        var next = translator.translateDataUrl(url, tr);
        if (next !== url) {
          var args = Array.prototype.slice.call(arguments);
          args[0] = next;
          return orig.apply(this, args);
        }
      } catch (_) {}
      return orig.apply(this, arguments);
    };
    wrapped.__agcn = true;
    target.loadURL = wrapped;
    target.__agcnLoadUrl = true;
  }

  function patchPages(electron) {
    if (electron.app && typeof electron.app.on === "function") {
      electron.app.on("web-contents-created", function (_event, contents) {
        try {
          wrapLoadUrl(contents);
        } catch (_) {}
      });
    }
    if (electron.BrowserWindow && electron.BrowserWindow.prototype) {
      wrapLoadUrl(electron.BrowserWindow.prototype);
    }
    if (electron.webContents && typeof electron.webContents.getAllWebContents === "function") {
      var all = electron.webContents.getAllWebContents();
      if (Array.isArray(all)) all.forEach(wrapLoadUrl);
    }
  }

  return {
    patchDialog: patchDialog,
    patchPages: patchPages,
    translateOptions: translateOptions,
  };
};
