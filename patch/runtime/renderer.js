// patch/runtime/renderer.js v1.0.1
// 主世界注入脚本入口（构建模板，patcher 内联展开为单段自包含脚本后注入）：
// 按顺序以 renderer-flags.js、renderer-dom.js 的内容替换下方两处标记，
// 再经 preload 的 webFrame.executeJavaScript 注入主世界；不加载任何远程资源。
// 词典与 DOM 开关标记位于 renderer-dom.js，异常时两段脚本各自隔离降级。
/*__AGCN_RENDERER_FLAGS__*/
/*__AGCN_RENDERER_DOM__*/
