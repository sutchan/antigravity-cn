(function () {
  "use strict";
  // patch/runtime/renderer.js v1.0.0
  // 主世界注入脚本：仅向本机回环 GetMendelFlags 数据帧补入 enable-i18n，并做渲染层缺口 DOM 翻译。
  // 全程 try/catch 隔离；任何失败保持应用原版行为，不阻塞启动。
  var __agcnDict = /*__AGCN_RENDERER_DICT__*/{};
  var __agcnEnableDom = /*__AGCN_ENABLE_DOM__*/true;

  // ---- 1) 启用官方 zh-CN：仅注入 enable-i18n 实验项 ----
  try {
    if (!window.__agyI18nExperimentHook) {
      var NativeWS = window.WebSocket;
      var ENABLE_I18N = { keyString: "enable-i18n", disabled: false };

      function patchFrame(raw) {
        if (typeof raw !== "string" || raw.indexOf("experimentConfig") < 0) return raw;
        try {
          var msg = JSON.parse(raw);
          if (!msg || msg.type !== "data" || !msg.payload || typeof msg.payload !== "object") return raw;
          var cfg = msg.payload.experimentConfig;
          if (!cfg || typeof cfg !== "object") return raw;
          var list = Array.isArray(cfg.experiments) ? cfg.experiments : (cfg.experiments = []);
          var found = false;
          for (var i = 0; i < list.length; i += 1) {
            if (list[i] && list[i].keyString === "enable-i18n") {
              list[i].disabled = false;
              found = true;
            }
          }
          if (!found) list.push(ENABLE_I18N);
          return JSON.stringify(msg);
        } catch (_) {
          return raw;
        }
      }

      function PatchedWebSocket(url, protocols) {
        var ws = protocols === undefined ? new NativeWS(url) : new NativeWS(url, protocols);
        var userHandler = null;
        var listeners = [];

        function deliver(raw) {
          var data = patchFrame(raw);
          var evt;
          try {
            evt = new MessageEvent("message", { data: data, origin: ws.url || "" });
          } catch (_) {
            evt = { type: "message", data: data, origin: ws.url || "" };
          }
          if (typeof userHandler === "function") {
            try {
              userHandler.call(ws, evt);
            } catch (err) {
              setTimeout(function () { throw err; }, 0);
            }
          }
          var snapshot = listeners.slice();
          for (var j = 0; j < snapshot.length; j += 1) {
            var entry = snapshot[j];
            if (entry.once) {
              var idx = listeners.indexOf(entry);
              if (idx >= 0) listeners.splice(idx, 1);
            }
            try {
              if (typeof entry.fn === "function") entry.fn.call(ws, evt);
              else if (entry.fn && typeof entry.fn.handleEvent === "function") entry.fn.handleEvent(evt);
            } catch (err2) {
              setTimeout(function () { throw err2; }, 0);
            }
          }
        }

        try {
          ws.addEventListener("message", function (e) {
            deliver(e && "data" in e ? e.data : e);
          });
        } catch (_) {}
        try {
          Object.defineProperty(ws, "onmessage", {
            configurable: true,
            enumerable: true,
            get: function () { return userHandler; },
            set: function (fn) { userHandler = typeof fn === "function" ? fn : null; }
          });
        } catch (_) {}
        var origAdd = ws.addEventListener.bind(ws);
        var origRemove = ws.removeEventListener.bind(ws);
        ws.addEventListener = function (type, fn, opts) {
          if (type === "message") {
            listeners.push({ fn: fn, once: !!(opts && typeof opts === "object" && opts.once) });
            return;
          }
          return origAdd(type, fn, opts);
        };
        ws.removeEventListener = function (type, fn, opts) {
          if (type === "message") {
            for (var k = listeners.length - 1; k >= 0; k -= 1) {
              if (listeners[k].fn === fn) { listeners.splice(k, 1); break; }
            }
            return;
          }
          return origRemove(type, fn, opts);
        };
        return ws;
      }

      PatchedWebSocket.prototype = NativeWS.prototype;
      try {
        PatchedWebSocket.CONNECTING = NativeWS.CONNECTING;
        PatchedWebSocket.OPEN = NativeWS.OPEN;
        PatchedWebSocket.CLOSING = NativeWS.CLOSING;
        PatchedWebSocket.CLOSED = NativeWS.CLOSED;
      } catch (_) {}
      window.WebSocket = PatchedWebSocket;
      window.__agyI18nExperimentHook = true;
    }
  } catch (_) {}

  // ---- 2) 渲染层缺口 DOM 翻译层 ----
  try {
    if (__agcnEnableDom && !window.__agyI18nDomHook) {
      var hasOwn = Object.prototype.hasOwnProperty;
      var dict = Object.create(null);
      var total = 0;
      for (var key in __agcnDict) {
        if (hasOwn.call(__agcnDict, key)) {
          dict[String(key).trim()] = __agcnDict[key];
          total += 1;
        }
      }
      if (total > 0) {
        var ASCII = /[A-Za-z]/;
        var SKIP_TAGS = { SCRIPT: 1, STYLE: 1, NOSCRIPT: 1, TEXTAREA: 1, CODE: 1, PRE: 1 };
        var ATTRS = ["placeholder", "title", "aria-label", "alt"];

        var translateValue = function (text) {
          if (typeof text !== "string" || !text || !ASCII.test(text)) return text;
          var m = /^(\s*)([\s\S]*?)(\s*)$/.exec(text);
          if (!m) return text;
          var core = m[2];
          if (!core || !ASCII.test(core) || !hasOwn.call(dict, core)) return text;
          return m[1] + dict[core] + m[3];
        };

        var shouldSkip = function (el) {
          var cur = el;
          while (cur && cur.nodeType === 1) {
            if (SKIP_TAGS[cur.tagName] === 1) return true;
            if (cur.getAttribute && cur.getAttribute("contenteditable") === "true") return true;
            if (cur.isContentEditable === true) return true;
            if (cur.hasAttribute && cur.hasAttribute("data-agy-i18n-skip")) return true;
            cur = cur.parentElement;
          }
          return false;
        };

        var handleText = function (node) {
          if (!node || node.nodeType !== 3) return;
          if (!node.parentElement || shouldSkip(node.parentElement)) return;
          var raw = node.nodeValue;
          var next = translateValue(raw);
          if (next !== raw) node.nodeValue = next;
        };

        var handleElement = function (el) {
          if (!el || el.nodeType !== 1 || shouldSkip(el)) return;
          for (var i = 0; i < ATTRS.length; i += 1) {
            var attr = ATTRS[i];
            if (el.hasAttribute(attr)) {
              var val = el.getAttribute(attr);
              var nextVal = translateValue(val);
              if (nextVal !== val) el.setAttribute(attr, nextVal);
            }
          }
        };

        var walk = function (root) {
          if (!root) return;
          if (root.nodeType === 3) { handleText(root); return; }
          if (root.nodeType === 1) {
            handleElement(root);
            if (shouldSkip(root)) return;
          }
          var walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
          var cur;
          while ((cur = walker.nextNode())) {
            try {
              if (cur.nodeType === 3) handleText(cur);
              else if (cur.nodeType === 1) handleElement(cur);
            } catch (_) {}
          }
        };

        var observer = new MutationObserver(function (mutations) {
          for (var i = 0; i < mutations.length; i += 1) {
            var m = mutations[i];
            try {
              if (m.type === "childList") {
                for (var a = 0; a < m.addedNodes.length; a += 1) walk(m.addedNodes[a]);
                if (m.target && m.target.nodeType === 3) handleText(m.target);
              } else if (m.type === "characterData") {
                handleText(m.target);
              } else if (m.type === "attributes") {
                handleElement(m.target);
              }
            } catch (_) {}
          }
        });

        var started = false;
        var startDom = function () {
          if (started) return;
          started = true;
          try {
            if (document.body) walk(document.body);
            var root = document.documentElement || document;
            observer.observe(root, {
              childList: true,
              subtree: true,
              characterData: true,
              attributes: true,
              attributeFilter: ATTRS
            });
          } catch (_) {}
        };
        if (document.readyState === "loading") {
          document.addEventListener("DOMContentLoaded", startDom, { once: true });
        } else {
          startDom();
        }
        window.addEventListener("load", startDom, { once: true });
        window.__agyI18nDomHook = true;
      }
    }
  } catch (_) {}
})();
