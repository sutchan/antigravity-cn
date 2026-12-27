(function () {
  "use strict";
  // patch/runtime/renderer-flags.js v1.0.2
  // 主世界注入脚本片段 1：仅向本机回环 GetMendelFlags 数据帧补入 enable-i18n。
  // 全程 try/catch 隔离；任何失败保持应用原版行为，不阻塞启动。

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

      // 仅允许本机回环地址进入实验项注入；远端 WebSocket 直接使用原生实例，避免污染外部数据帧
      function isLoopbackUrl(url) {
        if (typeof url !== "string") return false;
        try {
          var parsed = new URL(url);
          if (parsed.protocol !== "ws:" && parsed.protocol !== "wss:") return false;
          var host = parsed.hostname || "";
          return host === "127.0.0.1" || host === "::1" || host === "[::1]" || host === "localhost";
        } catch (_) {
          return false;
        }
      }

      function PatchedWebSocket(url, protocols) {
        if (!isLoopbackUrl(url)) {
          return protocols === undefined ? new NativeWS(url) : new NativeWS(url, protocols);
        }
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
})();
