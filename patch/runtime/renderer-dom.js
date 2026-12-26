(function () {
  "use strict";
  // patch/runtime/renderer-dom.js v1.0.1
  // 主世界注入脚本片段 2：渲染层缺口 DOM 翻译层（MutationObserver + 字典 + 跳过规则）。
  // 全程 try/catch 隔离；任何失败保持应用原版行为，不阻塞启动。
  var __agcnDict = /*__AGCN_RENDERER_DICT__*/{};
  var __agcnEnableDom = /*__AGCN_ENABLE_DOM__*/true;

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
