# M1 可行性验证报告（PoC）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/m1-feasibility.md` |
| 版本 | v1.0 |
| 日期 | 2026-12-26 |
| 基线版本 | Windows 版 Antigravity `2.43.1`（Electron `44.9.1`，`app.asar` SHA-256 `8f9bc53c…7703d2`） |
| 验证方式 | 在 `.tmp/poc` 沙箱副本（完整复制安装目录）中重打包 `app.asar` 并启动沙箱 `Antigravity.exe`；通过 CDP 读取真实渲染结果；真实安装目录全程未改动（复核哈希一致） |
| 关联文档 | `docs/application-analysis.md`、`docs/requirements.md` |

## 0. 结论摘要

| # | 验证项 | 结论 | 关键实测证据 |
| --- | --- | --- | --- |
| 1 | 启用官方 zh-CN 的最优注入路径 | **可行，已选定**：`dist/preload.js` 追加主世界注入脚本，包装 `window.WebSocket`，在本地 `GetMendelFlags` 响应的 `data` 帧中补入 `{keyString:"enable-i18n", disabled:false}` | `document.documentElement.lang === "zh-CN"`；`chrome.i18n.getMessage("1116840515626027528") === "语言"`；主界面/设置页出现简体中文；无需改 `language_server.exe`、不开启 `devMode`/`enable-developer-mode` |
| 2 | `app.asar` 主进程中文菜单重建 | **可行**：启动后读取 `Menu.getApplicationMenu()` 菜单树，按字典翻译 `label` 后经 `Menu.buildFromTemplate` 重建并 `setApplicationMenu` | 重建前后对比：`File/Edit/View/Window` → `文件/编辑/视图/窗口`，`New Window/Undo…/Actual Size…/Minimize…` 全部中文 |
| 3 | 更新后重打流程 | **可行**：补丁器按「版本 + 原始/补丁后 SHA-256 + 清单」管理生命周期；模拟 2.43.1→2.43.2 更新可自动重打；不兼容版本安全中止；卸载还原逐字节一致 | 安装/幂等/模拟更新重打/拒绝不兼容/还原 5 类状态全部符合预期，还原后 SHA-256 与原文件一致 |
| 4 | 注入层词库增强可行性 | **可行**：主世界 DOM 翻译层（`MutationObserver` + 词典）可替换硬编码文案与 `placeholder/title/aria-label/alt`，支持跳过规则与空白保留 | 合成 DOM 测试：`Provide Feedback`→`提供反馈`、`placeholder="Code Search"`→`代码搜索`、`title="System Settings"`→`系统设置`；`data-agy-i18n-skip` 按预期跳过 |

## 1. 官方 zh-CN 启用路径（已实测）

### 1.1 关键事实

- Hub 渲染进程的 `lsClient` 默认走 **WebSocket**（`ws://127.0.0.1:<port>/connect-websocket`，`occ` 类），不是 fetch。`unary` 发送的 start 帧为：
  `{"streamId":…,"type":"start","procedure":"/exa.language_server_pb.LanguageServerService/GetMendelFlags","stream":false,"headers":{…},"payload":{}}`（**payload 必须是 JSON 对象，不是字符串**）。
- 实测服务端响应帧（独立 `language_server.exe` + Node WebSocket 客户端）：
  - `{"streamId":"…","type":"data","payload":{"experimentConfig":{},"webrtcMeshReady":false}}`
  - `{"streamId":"…","type":"end","statusCode":200}`
  - CSRF 错误时：`{"streamId":"…","type":"end","statusCode":401,"error":{"code":"unauthenticated","message":"unauthenticated: invalid CSRF token"}}`
- 渲染层 `c$e()` 把 `experimentConfig.experiments` 按 `keyString` 建映射，`getExperimentEnabled(k)` 返回 `存在 && !disabled`；`s7e()` 判定顺序为：`devMode` → `enable-developer-mode` 实验/自定义覆盖 → 最终 `getExperimentEnabled("enable-i18n")`。
- 实测确认：**只需注入 `enable-i18n` 一项**。若同时注入 `enable-developer-mode`，设置页会露出开发者设置/环境信息，属不必要副作用，已放弃。

### 1.2 PoC 实现（最终选型）

1. 在 `dist/preload.js` 末尾追加安装函数，复用 preload 已有的 `electron_1.webFrame.executeJavaScript(...)` 机制（官方自身也用它把 `Storage.prototype` 钩子写入主世界），在页面脚本执行前把 hook 安装到主世界：
   - 记录 `window.__agyI18nExperimentHook` 防重复；
   - 保存原生 `WebSocket`，用包装构造函数替换 `window.WebSocket`（保留 `prototype`/静态常量）；
   - 对每个实例把 `onmessage` 改为实例级访问器，并在构造时注册自身的 `message` 监听：仅当入站字符串帧可解析为 `type === "data"` 且 `payload.experimentConfig` 为对象时，向 `payload.experimentConfig.experiments` 追加/修正 `{keyString:"enable-i18n", disabled:false}`，再用 `new MessageEvent('message', {data: 改写后的帧})` 回调原处理器；未命中的帧原样回调。
   - 全部逻辑包在 `try/catch` 中，`executeJavaScript` Promise 亦 `.catch(() => {})`；hook 失效时应用回退为原版英文，不影响启动。
2. **不修改** `language_server.exe` 内嵌 `main.js`、`zh-CN.json`；不写 `jetski.developer.customFlagOverrides`（该路径依赖 `devMode` 或 `enable-developer-mode` 实验，且会暴露开发者设置）。
3. 若未来版本把传输切到 fetch（如 `?useWebSocket=false` 的 `C0e` 路径），按同一思路补充包装 `window.fetch` 拦截 `GetMendelFlags` 响应 JSON 即可（本期未实现，列为适配项）。

### 1.3 实测结果

- 启动沙箱 `Antigravity.exe` 后，约数秒内 HTML 根属性被官方框架置为 `lang="zh-CN"`，`chrome.i18n.getMessage` 返回中文（如 `语言`）。
- 主界面显示「新建对话 / 对话 / 设置 / 很高兴见到您。接下来做什么？ / 未选择模型 / 随时提问，@ 可提及，/ 可执行操作」等简体中文；右上横幅「已根据您的系统设置将显示语言自动设为“简体中文”。」（官方自动切换逻辑，带「还原 / 关闭」）。
- 通过点击「设置」打开设置页：`#appearance-language` 存在（`div`，文本「语言 / 应用界面的显示语言 / 系统默认设置」）；设置分类（常规、外观、键盘快捷键、通知、智能体、用量、权限、浏览器、插件、系统、运行环境……）与页面内容均为中文。

### 1.4 已知表现与注意点

- **首屏英文闪烁（时序）**：i18n 启用状态未及时返回时框架会打日志 `[i18n] Timed out after 1500ms waiting for enabled state; defaulting to en`，先以英文启动，实验值到达后再自动切中文。沙箱（隔离数据目录、未预置登录缓存）实测需 8–17 秒（同期 `auth_startup_result` 耗时约 9–10 秒）；真实 profile 预计更快但无保证。不影响可用性，验收时按「最终稳定为中文」判定。
- **系统语言依赖**：自动切换依据系统语言（本机 `zh-CN`）。英文系统用户需在「设置 → 外观/语言」选择简体中文（官方原生能力），或后续由补丁器通过官方存储服务预置 `agy.locale=zh-CN`。实测**直接写 `localStorage['agy.locale']` 无效**（i18n 从 storageService 读取，设置页仍显示「系统默认设置」），不要采用该写法。
- hook 仅改写本机回环 `127.0.0.1` 上 LS 返回的 Mendel 实验帧，不发起/篡改外部网络请求，不涉及 Cookie、Token、认证数据。

## 2. 主进程中文菜单重建（已实测）

- 实测 `Menu.getApplicationMenu()` 在 `setupApplicationMenu(url)` 之后包含的菜单树：
  - `File`（`New Window`、`Exit[role=quit]`）
  - `Edit`（`Undo`、`Redo`、`Cut`、`Copy`、`Paste`、`Delete`、`Select All`，均为菜单模块重建的无 role 自定义项）
  - `View`（`Reload`、`Force Reload`、`Toggle Developer Tools`、`Actual Size`、`Zoom In`（含一个隐藏快捷键别名）、`Zoom Out`、`Toggle Full Screen[role=togglefullscreen]`）
  - `Window`（`Minimize[role=minimize]`、`Zoom[role=zoom]`、`Close[role=close]`）
  - Windows 下无 `Help` 顶层菜单，因此 `Docs` 未被加入（原版既有行为）。
- PoC 方案：新增模块 `dist/agy-i18n-menu.js`，在 `dist/main.js` 的 `(0, menu_1.setupApplicationMenu)(url);` 之后调用 `rebuildLocalizedApplicationMenu()`：
  1. 读取当前 `Menu.getApplicationMenu()`，递归把 `MenuItem` 转成模板对象，保留 `role/type/id/accelerator/icon/enabled/visible/checked/click/submenu`；
  2. 对 `label`/`sublabel` 做字典翻译（顶层菜单 `File→文件`、`Edit→编辑`、`View→视图`、`Window→窗口`、`Help→帮助`、`Exit/Quit→退出` 等）；
  3. `Menu.buildFromTemplate(translatedTemplate)` → `Menu.setApplicationMenu(next)`。
- 实测重建结果（`Menu.getApplicationMenu()` 回读）：`文件（新建窗口、退出）/ 编辑（撤销、重做、剪切、复制、粘贴、删除、全选）/ 视图（重新加载、强制重新加载、切换开发者工具、实际大小、放大、缩小、切换全屏）/ 窗口（最小化、缩放、关闭）`，role 型菜单项行为保留。
- 适配注意：
  - Electron 返回的 role 名为**小写**（如 `filemenu`、`togglefullscreen`），判断时需大小写不敏感；
  - `addWslConnectMenu(menu)` 是 `setupApplicationMenu` 内异步追加，若要有中文 WSL 子项，需在异步完成后再翻译一次，或包装 `addItemToSubmenu`/整棵菜单重译；
  - `dist/menu.js` 内 `configureEditMenu`/`configureViewZoomMenu`/`addItemToSubmenu` 依赖英文 label（`File/Edit/View/Help`）查找——PoC 在 `setupApplicationMenu` 整体执行完后再重建，规避了该依赖；正式补丁建议保持「先原逻辑建菜单、最后统一重建」的顺序；
  - Windows 下窗口使用 `titleBarStyle:'hidden'`，原生菜单栏通常不可见；菜单中文主要通过快捷键语义、托盘与开发者工具可达路径体现，验收时可用主进程菜单树断言 + macOS/显式菜单栏场景观察；
  - 托盘、退出确认/更新提示等主进程对话框与 HTML 模板属 `dist/*.js` 内字符串字面量，尚未在本次 PoC 逐项实测，M2/M3 按「词条字典 + 源码字面量替换」处理（`dist/tray.js`、`dist/updater.js`、`dist/main.js`、`dist/remote/disconnectedPage.js` 等）。

## 3. 更新后重打流程（已实测）

在独立目录对 `app.asar` 副本演练完整生命周期（清单字段：`schema / patchVersion / appVersion / originalSha256 / patchedSha256 / backupSha256 / modifiedFiles / patchedAt`）：

| 步骤 | 操作 | 结果 |
| --- | --- | --- |
| 1 | 初始文件 2.43.1 | SHA-256 `8f9bc53c…7703d2` |
| 2 | 安装补丁 | `patched`；写入备份（SHA 同原始）、清单、补丁后 asar（SHA `71fd6390…`）；补丁含 `dist/main.js`、`dist/preload.js`、新增 `dist/agy-i18n-menu.js` |
| 3 | 检查补丁内容 | preload hook 存在、main 注入存在、菜单模块存在，`package.json` 版本 2.43.1 |
| 4 | 再次安装 | `already-patched`（当前哈希等于清单 `patchedSha256`，不做任何写入） |
| 5 | 模拟自动更新（用 2.43.2 原版 asar 整体替换） | 现文件 2.43.2，SHA `009dfab0…`；旧清单/备份仍保留 |
| 6 | 再次安装 | 识别为 `repatch-after-update`（from 2.43.1 → 2.43.2），备份刷新为新原版（SHA `009dfab0…`），重新打补丁成功（SHA `0e716082…`） |
| 7 | 检查 | 3 项注入均在，版本 2.43.2 |
| 8 | 卸载 | 从备份还原，`byteIdenticalToBackup: true`（SHA 等于 2.43.2 原版） |
| 9 | 模拟不兼容更新（3.0.0 且删除 `setupApplicationMenu` 锚点） | `incompatible`，报「anchor missing in dist/main.js」，**文件未被改动**（`fileShaUnchanged: true`） |

- 锚点策略验证：补丁仅依赖少量稳定锚点（`dist/main.js` 的 `setupApplicationMenu(url)` 调用、preload 末尾追加、新增独立模块），不依赖大段压缩代码逐字匹配；版本/哈希不符时安全拒绝。
- 正式补丁器设计修正（PoC 以「清单/备份放 asar 同目录」简化，正式版需调整）：
  1. **备份与清单放安装目录之外**（如 `%LOCALAPPDATA%\antigravity-cn\` 或应用 userData 下的工具目录），避免自动更新整体替换安装目录时被清理导致备份丢失；
  2. `uninstall` 增加保护：仅当当前 `app.asar` 的 SHA-256 等于清单 `patchedSha256` 时才用备份还原；若已被更新替换为新原版，则仅清理过期清单与备份，禁止用旧版备份覆盖新版文件；
  3. 写入采用临时文件 + 原子重命名；安装前检测 Antigravity 进程是否运行并中止；清单记录工具版本与支持版本区间，供诊断导出。
- 未验证边界：真实 NSIS 自动更新流程（下载并运行安装包后重启）未在本次离线沙箱中执行；以「新版原版 asar 整体替换」模拟覆盖同一行为面。

## 4. 注入层词库增强（已实测）

- 官方 zh-CN 目录 7,577 键、0 缺失；渲染层主流程可见文案（主界面、设置页）实测已全部中文。剩余缺口是**硬编码在渲染层 JSX/拼接逻辑中的英文字符串**（前期静态分析约 247 条候选，如 `Provide Feedback`、`Code Search`、`Archive Workspace`、`New Workspace`、`Copy Trajectory ID` 等），它们不走 `chrome.i18n.getMessage`，故不能靠扩充语言 JSON 解决。
- 选定方案：在 1.2 的主世界 hook 中追加 **DOM 翻译层**：
  - 启动时遍历 `document.body` 文本节点与 `placeholder/title/aria-label/alt` 属性，对去空白后精确匹配词典的字符串替换并保留首尾空白；
  - `MutationObserver` 监听 `childList/characterData/attributes`，覆盖 React 后续渲染与提示条；
  - 跳过 `SCRIPT/STYLE/NOSCRIPT/TEXTAREA/CODE/PRE`、`contenteditable="true"` 与 `[data-agy-i18n-skip]`；仅处理含 ASCII 字母的文本，命中失败原样返回（O(1) 字典查找）；
  - 防重复标记 `window.__agyI18nDomHook`，异常不影响页面。
- 实测（沙箱真实页面内注入合成节点并等待 400ms）：
  - `<button>Provide Feedback</button>` → `提供反馈`
  - `<input placeholder="Code Search" title="System Settings">` → `placeholder="代码搜索"`、`title="系统设置"`
  - `<span>  Not connected  </span>` → `"  未连接  "`（空白保留）
  - `<p data-agy-i18n-skip>Provide Feedback</p>` → 保持英文（跳过规则生效）
- 边界与 M2 工作：
  - 词典需按版本从渲染层缺口清单生成并人工审校；带变量/插值的拼接句（如 `Current parameter: X`）需支持模板/正则而非纯精确匹配；
  - 避免误译用户内容：仅对白名单化的 UI 精确串生效，聊天消息区/输入框/代码块默认跳过，并以 `data-agy-i18n-skip` 作为逃生口；
  - 性能：主界面首次遍历 + 局部观察器对 250+ 节点页面开销可接受，但仍需在 M4 做冷启动耗时对比（目标 ≤1 秒增量）；
  - 官方 `chrome.i18n.getMessage` 拦截仅能覆盖已有/缺失键（当前静态 ID 已 100% 在目录内），无法覆盖硬编码 JSX，故不作为主方案。

## 5. 最终技术选型（M2/M3 实施依据）

1. **改写对象**：仅 `resources/app.asar`（保留原文件备份）：
   - `dist/preload.js`：追加主世界注入装载（`webFrame.executeJavaScript`）+ 原样保留全部原有逻辑；
   - `dist/main.js`：在 `(0, menu_1.setupApplicationMenu)(url);` 后调用新增模块；
   - 新增 `dist/agy-i18n-menu.js`（PoC 临时命名；正式实现见 `docs/architecture.md` 的 `dist/agy-i18n-main*.js`）：菜单重建 + 后续主进程词条工具；
   - M2/M3 按词库对 `dist/menu.js`、`dist/tray.js`、`dist/updater.js` 等主进程字面量做定点替换（锚点式，失败即拒绝）。
2. **启用官方中文**：preload → 主世界包装 `WebSocket` → 仅在 `GetMendelFlags` 数据帧补 `enable-i18n`；不注入 `enable-developer-mode`；不开启 `devMode`；不改 `language_server.exe`。
3. **缺口补齐**：同一主世界脚本内的 DOM 词典层；词库文件由补丁器安装到工具目录并由 preload 读取/内嵌（实现时确定打包方式）；运行时禁止远程加载。
4. **更新兼容**：工具目录保存备份、清单与版本适配表（不在安装目录内）；安装/重打/卸载按第 3 节状态机与哈希校验执行；不兼容版本明确中止且零写入。
5. **失败安全**：所有注入逻辑 try/catch + Promise catch；任何一步失败应用保持英文可启动、无白屏。

## 6. 遗留事项

- M2：基于缺口清单产出补充词库（含主进程字符串与 HTML 模板）；确认是否需要在安装时预置 `agy.locale=zh-CN`（需通过官方 storageService，而非 localStorage）。
- M3：正式补丁器（Node/TS 或 PowerShell/Go 形态与是否需要 GUI 待拍板）；将备份/清单移出安装目录并实现卸载保护逻辑。
- M4：在真实 profile 下测量首屏英文闪烁时长；在可交互场景回归菜单点击、对话框、托盘、更新提示与还原后行为。
