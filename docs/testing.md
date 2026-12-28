# 测试说明

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/testing.md` |
| 版本 | v1.9 |
| 日期 | 2026-12-28 |
| 状态 | 现行（自动化测试套件 24 套件 / 71 用例；当前版本 1.0.5；部分手工边界未逐项验证，见 §2.3、§2.7 与 §6） |
| 关联文档 | `docs/requirements.md` §7、`docs/m1-feasibility.md`、`docs/architecture.md`、`docs/glossary.md` |

## 1. 测试目标与原则

1. **验证可逆性**：安装/卸载后文件哈希逐字节一致、用户配置键不被误删。
2. **验证更新兼容**：应用更新后能识别并重打，不兼容版本零写入拒绝。
3. **验证汉化效果与不破坏功能**：官方 zh-CN 启用、主进程与缺口文案中文显示，登录/会话/终端/文件操作/更新检查等核心流程正常，无白屏崩溃。
4. **沙箱隔离**：一切会改写文件的验证均在 `.tmp/` 沙箱副本与隔离数据目录中进行；**严禁改动真实安装目录与用户数据**。
5. **证据优先**：测试结论必须来自实际命令输出、哈希、CDP 断言或截图；未执行的项标注「未验证」，不得推断为通过。

## 2. 当前测试状态

截至 2026-12-28（项目版本 1.0.5；M1/M2/M3 完成，M4 `minimal` 真实 CDP 沙箱回归、`full` 真实 asar 副本与真实应用隔离回归完成，并补齐故障注入、网络抓包与真实引导页运行时 DOM 抽样）：

| 项 | 状态 |
| --- | --- |
| 自动化测试套件（`tests/`） | 已建立：24 套件 / 71 用例（`npm run check` 全绿，含边界静态审计），覆盖词库校验、翻译核心（含单词字面量模板防误伤）、运行时契约、补丁生命周期、回滚与配置键（`cli-rollback.test.mjs`）、注入合成沙箱、`full` 模式主进程壳层（菜单/托盘/对话框/辅助页面/字面量）、中低危加固（`core-hardening`/`cli-hardening`/`cli-rollback-resilience`）与边界审计/词库审校工具（`lexicon-tools`） |
| CI 配置 | 已建立（2026-12-26）：`.github/workflows/ci.yml` 在 push/PR 到 `main`/`develop` 时于 `windows-latest` / Node 20 运行 `npm run check`（含 `check:version`）、`node patch/cli.mjs --version`、`npm run build:patch` 并上传构建产物与报告；`release.yml` 在 `push tag v*` 时自动构建并发布 Release，详见 §10 |
| 词库校验脚本 | 已落地：`scripts/validate-locales.mjs` + 拆分模块，`npm run validate` 通过 |
| M1 沙箱 PoC 实测 | 已完成，覆盖官方中文启用、主进程菜单重建、补丁生命周期与 DOM 翻译层（证据见 `docs/m1-feasibility.md`） |
| M4 真实应用 CDP 沙箱回归（`minimal`） | 已完成（2026-12-26）：真实 2.43.1 安装目录复制到 `.tmp/` 沙箱，隔离 profile 启动沙箱 `Antigravity.exe`，CDP 断言 lang=zh-CN、`chrome.i18n.getMessage=语言`、页面中文、DOM 翻译与跳过规则全部通过，真实目录哈希前后一致（详见 §2.1） |
| `full` 模式真实 asar 副本沙箱验证（M3） | 已完成（2026-12-26）：真实 2.43.1 `app.asar` 复制到 `.tmp/` 副本执行 `install --mode full` / 重复安装 / `diagnose` / `uninstall`，9 项 `modifiedFiles`、两处锚点注入与 3 个模块无占位残留、字面量替换生效、卸载逐字节还原，真实安装目录哈希前后一致（详见 §2.2） |
| M4 `full` 真实应用隔离回归 | 已完成（2026-12-26）：隔离沙箱启动真实应用，加载遮罩、Hub 引导页（`lang=zh-CN`/中文文案/i18n/hooks/DOM 探针）、主进程菜单树与 role/accelerator、辅助页均通过；发现并修复 `Open {appName}` 模板误伤；详见 §2.3 |
| 故障注入与降级（1.0.5） | 已完成（2026-12-28）：隔离沙箱注入三类变体启动真实应用：注入脚本抛错（T-SAFE-01）应用回退英文正常启动、无白屏/崩溃；词典清空（T-SAFE-04 变体）保持官方中文、DOM 扩展停用、无异常；停用实验注入并清空词典回退官方 `en`、无白屏、辅助页仍 `zh-CN`；真实 `zh-CN.json` 请求失败拦截因本轮高负载环境未取得有效证据，T-SAFE-04 标「部分」（详见 §2.7） |
| 网络抓包与存储核对（1.0.5） | 已完成（2026-12-28）：原版/补丁/故障场景请求主机集合一致（仅本机回环 `127.0.0.1` 与 `fonts.googleapis.com`/`fonts.gstatic.com` 加载字体），WebSocket 仅回环 `connect-websocket`，`enable-i18n` 帧为 0；`document.cookie` 为空、叠加 Cookie 0 个、`localStorage` 仅官方 `agy_session_csrf_token`、`sessionStorage` 空；运行时脚本静态审计无网络/存储 API（详见 §2.7） |
| 运行时 DOM 动态抽样（1.0.5） | 已完成（2026-12-28）：真实引导页 `Runtime.evaluate` 执行 19 项断言全部通过（动态插入文本、`placeholder/title/aria-label` 变更、`characterData`、`replaceChildren`、`PRE`/`code`/`contenteditable`/`data-agy-i18n-skip`/`TEXTAREA`/嵌套跳过、整句/半句/中英混合/路径/品牌/模板 `Open {appName}` 不变、首尾空白保留），见 §2.7 |
| 真实安装目录复核 | M4 与发版前回归前后复核一致：`app.asar` `8f9bc53c…7703d2`、`Antigravity.exe` `ecaae62e…c5bca2cf`、`language_server.exe` `4983d9bd…7b58152674` 未变化；真实 `.gemini` 本轮未被改动（mtime 仍为 2026-08-12T15:38:59Z）；1.0.5 沙箱回归后复核仍一致 |
| 未验证边界 | 真实 NSIS 自动更新流程（以「新版原版 asar 整体替换」模拟）；已登录真实 profile 的设置页/横幅/菜单点击与聊天区 DOM 抽样；系统对话框、托盘点击与系统通知弹出；SSH/远程/设备授权/计算机使用问答；真实 `zh-CN.json` 请求失败回退（T-SAFE-04 部分，§2.7）；主进程菜单钩子抛错降级（T-MENU-04 变体已生成未运行）；T-SAFE-05 全量哈希对比；T-LOC-06 未实现（详见 §2.3、§2.4、§2.7 与 §6） |

### 2.1 M4 真实应用 CDP 沙箱回归记录（2026-12-26）

**环境**：Windows 11 IoT Enterprise LTSC 2024 x64；Node v24.24.0；Antigravity 2.43.1（真实安装目录 `%LOCALAPPDATA%\Programs\antigravity`，测试期间真实应用正在运行，4 个进程未关闭、未改动）。

**步骤与证据**：

| 步骤 | 命令/操作 | 实际结果 |
| --- | --- | --- |
| 1 沙箱复制 | `robocopy` 完整复制真实安装目录到 `.tmp/m4-sandbox/antigravity` | 655 MB，耗时 7.7 秒；沙箱 `app.asar` SHA-256 与真实一致 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2` |
| 2 进程检测（T-PAT-07） | `node patch/cli.mjs install --install-dir <沙箱> --data-dir <沙箱数据>`（真实应用运行中） | 退出码 11；提示「检测到 Antigravity 相关进程正在运行：Antigravity.exe、language_server.exe」；沙箱 `app.asar` 哈希未变（零写入） |
| 3 沙箱安装（T-PAT-01/T-PERF-01） | 以 `main(argv, deps)` 注入空进程检测（沙箱测试专用，无 CLI 绕过开关）执行 `install` | 926 ms 完成，`status: patched`，`appVersion: 2.43.1`，`mode: minimal`，`backupSha256` 等于原始哈希；`patchedSha256` 修复后为 `591f8f2e26b6bf39f4419d761e06b2ac47670675303455acbf091f46bf36c8ca` |
| 4 幂等与状态（T-PAT-02） | 再次 `install`；`status --json` | `already-patched`（零写入）；`status: patched`、`backupIntact: true` |
| 5 缺陷发现与修复 | 首次隔离启动 CDP 检查 | 发现 `window.__agyI18nExperimentHook`/`__agyI18nDomHook` 未安装：Electron 默认 sandbox preload 不支持 `require("./agy-i18n-core.js")` 相对模块；已将主世界脚本以 JSON 字面量内联进 `preload.js` 装载片段，并在 `tests/runtime-contract.test.mjs` 增加「preload 内联且无相对 require」回归断言（27 用例通过） |
| 6 CDP 回归（T-I18N-01/T-DOM-01～04） | 沙箱 `Antigravity.exe` 启动参数 `--remote-debugging-port=9333 --user-data-dir=<沙箱>/UserData`，并重定向 `USERPROFILE/HOME/APPDATA/LOCALAPPDATA` 到 `.tmp`；Node 脚本连接 `http://127.0.0.1:<cdp>/json/list` 中的 hub 页面 target，轮询 `Runtime.evaluate` | 两次修复后运行：`stableAtMs` 分别为 12,250 ms 与 8,548 ms；`document.documentElement.lang === "zh-CN"`；`chrome.i18n.getMessage("1116840515626027528") === "语言"`；页面文本为中文引导页「欢迎使用 Antigravity / 使用 Google 账号继续 / 使用企业 SSO / 遇到问题？请告诉我们」；`wsHook=true`、`domHook=true`；主世界未捕获异常 0 |
| 7 DOM 翻译真实页面探针 | 在真实页面注入合成节点 `<button>Archive Workspace</button>`、`<input placeholder="System Settings" title="Open in Code Search">`、`<span data-agy-i18n-skip>Archive Workspace</span>`、`<span>  Render failed  </span>`、`<pre>Archive Workspace</pre>`，等待 500 ms | `归档工作区`；`placeholder=系统设置`、`title=在代码搜索中打开`；跳过标记保持 `Archive Workspace`；空白保留为 `"  渲染失败  "`；`pre` 内保持英文；全部符合预期 |
| 8 截图核对 | CDP `Page.captureScreenshot` 保存到 `.tmp` 后人工查看（已随临时目录清理） | 画面为简体中文引导页（Logo、欢迎标题、Google/SSO 按钮、底部反馈链接），无乱码/白屏 |
| 9 卸载还原（T-PAT-05） | 退出沙箱进程后执行 `uninstall` | `status: restored`，`uninstall-exit=0`，沙箱 `app.asar` SHA-256 恢复为 `8f9bc53c…7703d2`；`status` 为 `not-installed`，清单与备份已清理 |
| 10 收尾核对 | 进程与真实目录哈希检查 | 沙箱进程 0 个；真实 Antigravity 进程仍 4 个；真实 `app.asar` / `Antigravity.exe` / `language_server.exe` 哈希与测试前完全一致；`.tmp/m4*` 已清理 |

**发现与限制**：

- **沙箱 profile 隔离教训**：仅重定向 `APPDATA`/`LOCALAPPDATA` 与 `--user-data-dir` 不足以隔离应用：其语言服务器以 `--app_data_dir antigravity` 读写了真实 `%USERPROFILE%\.gemini\antigravity`（首次沙箱尝试在真实 `.gemini` 产生 `daemon\hub_41520.json` 等文件；后续运行已同时重定向 `USERPROFILE`/`HOME`）。该残留文件清理待用户确认；沙箱验证规范已补充到 §4.1 与 `docs/install-deploy.md` §6.2。
- 隔离全新 profile 下界面停留在引导/登录页（`/onboarding`），因此设置页语言切换、自动横幅交互（T-I18N-02/03/04）、已登录主界面与真实 `agy.locale` 持久化未在本次回归覆盖。
- 本次回归时 `full` 模式尚未实现，主进程菜单/对话框/托盘/辅助页面（T-MENU/T-SHELL）未在本次验收；其后已在 §2.2/§2.3 补齐 `full` 模式验证，剩余真实界面边界仍归 T-M4-01。
- 首屏英文闪烁：隔离新 profile 下启动到稳定中文为 8.5～12.3 秒；原版/补丁启动耗时对照已在 §2.4 补齐（补丁版未测得更慢，增量 ≤1 秒目标满足，见 §2.4）。
- 运行中应用探测 `wsl.exe` 被本机安全策略阻止（应用日志报 `spawn EPERM`），属于测试环境限制，与本补丁无关。

### 2.2 M3 full 模式主进程壳层测试记录（2026-12-26）

**自动化测试**（`npm run check`，当时 13 套件 / 44 用例全绿；2026-12-26 发版前增至 45 用例）中 `full` 模式相关新增：

- `tests/full-build.test.mjs`：主进程模板标记与语法、`injectMainShell` 锚点唯一性与重复/缺失拒绝、`minimal` 不改 `main.js`、`full` 写入两处钩子与 3 个模块、通知标题/托盘状态字面量替换、`full`/`minimal` 沙箱安装/幂等/诊断/卸载与不兼容/缺锚点/模式切换拒绝；
- `tests/full-menu.test.mjs`：应用菜单重建（顶层 `文件/编辑/帮助`、role 项、accelerator 保留、点击回传英文 label）、异步追加 WSL 菜单项、`buildFromTemplate` 托盘模板与失败回退、托盘提示与上下文菜单原地翻译；
- `tests/full-shell.test.mjs`：退出确认/更新/错误/WSL/文件对话框选项翻译且不修改原对象、`data:text/html` 向导/断连页/加载遮罩翻译与 `lang="zh-CN"`、普通 URL 不改、`executeJavaScript` 动态状态翻译；
- `tests/main-literals.test.mjs`：目标字面量缺失/重复/目标文件缺失拒绝构建。

**真实 2.43.1 asar 副本沙箱**（仅复制 `app.asar` 到 `.tmp/` 副本，注入空进程检测，不启动应用、不改真实安装目录）：

| 步骤 | 实测输出 |
| --- | --- |
| `install --mode full` | 退出码 0，370 ms，`status: patched`，`mode: full`，`modifiedFiles` 9 项：`dist/agy-i18n-core.js`、`dist/agy-i18n-main-menu.js`、`dist/agy-i18n-main-shell.js`、`dist/agy-i18n-main.js`、`dist/agy-i18n-translator.js`、`dist/computer/computerTray.js`、`dist/computer/desktopTrayController.js`、`dist/main.js`、`dist/preload.js` |
| 产物校验 | 8,811,033 字节；`dist/main.js` 两处注入标记各 1 次；3 个主进程模块无 `/*__AGCN_` 残留且 `vm.Script` 语法合法；`computerTray.js` 通知标题与 `desktopTrayController.js` 状态文案已替换 |
| 重复 `install --mode full` | 退出码 0，`already-patched`，`app.asar` 哈希不变 |
| `diagnose` | 退出码 0，`anchorsOk: true`，`detectedVersion: 2.43.1`，`mode: full` |
| `uninstall` | 退出码 0，`restored`，SHA-256 还原 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2` |
| 真实目录核对 | 真实 `%LOCALAPPDATA%\Programs\antigravity\resources\app.asar` SHA-256 前后一致 `8f9bc53c…7703d2`；`.tmp/tm3/` 临时产物已清理 |

**边界说明**：本次未启动真实 Antigravity 应用，T-MENU/T-SHELL 的真实界面显示、系统通知弹出与交互验收仍归 T-M4-01；合成测试通过假 Electron 对象覆盖钩子行为，asar 副本验证覆盖构建产物与生命周期。

### 2.3 M4 full 模式真实应用隔离回归与修复（2026-12-26）

**环境与沙箱**：Windows 11 IoT Enterprise LTSC 2024 x64；Node v24.24.0；真实安装目录 `%LOCALAPPDATA%\Programs\antigravity` 完整复制到 `.tmp/release-test/antigravity`（真实 `app.asar` SHA-256 `8f9bc53c…7703d2`）；启动沙箱 `Antigravity.exe` 时隔离 `USERPROFILE`/`HOME`/`APPDATA`/`LOCALAPPDATA`、`--user-data-dir` 指向沙箱，并开启 `--remote-debugging-port` 与 `--inspect` 采集 CDP/主进程证据；真实应用 4 个进程全程未关闭。

| 用例/步骤 | 操作与实测结果 |
| --- | --- |
| `full` 安装/幂等（T-PAT-01/02） | 沙箱副本 `install --mode full`：退出码 0，约 252 ms，`status: patched`、`mode: full`；修复后产物 8,811,522 字节、SHA-256 `92e3441a15872ee1f59c2d46fe8bf66ec781deba11d601526f453c1448e95b60`；`dist/main.js` 两处钩子各 1 处；3 个主进程模块无 `/*__AGCN_` 残留且 `vm.Script` 语法合法；通知标题与托盘状态字面量已替换；重复安装 `already-patched` 且哈希不变；`status` `backupIntact: true`；`diagnose` `anchorsOk: true`、`detectedVersion: 2.43.1` |
| 运行中保护（T-PAT-07） | 真实应用运行中通过真实 CLI 对沙箱执行 `install`/`uninstall`：均退出码 11、消息「检测到 Antigravity 相关进程正在运行」，零写入 |
| 加载遮罩（T-SHELL-05） | CDP 读取 `data:text/html;charset=utf-8` 加载页：`lang: zh-CN`，窗口按钮 `title` 为 `最小化/最大化/关闭`，无页面错误；截图核验为深色 Logo 加载画面 |
| Hub 引导页（T-I18N-01、T-DOM-01～04） | 隔离新 profile 约 8.7～10.5 秒进入 `http://127.0.0.1:<port>/onboarding`：`readyState: complete`、`lang: zh-CN`、`title: Antigravity`、正文「欢迎使用 Antigravity 使用 Google 账号继续 使用企业 SSO 遇到问题？请告诉我们」、`chrome.i18n.getMessage('1116840515626027528') === '语言'`、`__agyI18nExperimentHook`/`__agyI18nDomHook` 均为 `true`；页面未捕获异常 0 |
| DOM 真实页面探针 | 合成节点：`Archive Workspace`→`归档工作区`；`placeholder="System Settings"`→`系统设置`；`title="Open in Code Search"`→`在代码搜索中打开`；`data-agy-i18n-skip` 与 `<pre>` 保持英文；首尾空白保留为 `"  渲染失败  "` |
| 主进程菜单树（T-MENU-01/02） | 经主进程 Inspector 读取 `Menu.getApplicationMenu()`：顶层「文件/编辑/视图/窗口」，子项全部中文（退出/撤销/重做/剪切/复制/粘贴/删除/全选/重新加载/强制重新加载/切换开发者工具/实际大小/放大/缩小/切换全屏/最小化/缩放/关闭）；role 与 accelerator 保持（`undo` `CommandOrControl+Z`、`redo` `Control+Y`、`reload` `CmdOrCtrl+R`、`togglefullscreen` `F11`、`minimize` `CommandOrControl+M`、`close` `CommandOrControl+W` 等）；`Menu.buildFromTemplate`/`Menu.setApplicationMenu`/`Tray.setToolTip`/`Tray.setContextMenu` 与 5 个 `dialog.*` 方法包装标记均为 `true` |
| 主进程辅助页（T-SHELL-05） | 主进程创建隐藏窗口加载 `data:text/html`：`lang` 写为 `zh-CN`；向导段整句译为中文且保留 `Antigravity IDE`；`Reopen Locally`→`在本地重新打开`；`title="Minimize"`→`最小化`；修复后 `title="Open in Code Search"` 保持英文，不再误译为「打开 in Code Search」 |
| 卸载还原（T-PAT-05） | 沙箱 `uninstall`：退出码 0，123～214 ms，`status: restored`，SHA-256 还原 `8f9bc53c…7703d2`；`status: not-installed`；再次卸载退出码 14 |
| 真实目录与用户数据核对 | 真实 `app.asar`/`Antigravity.exe`/`language_server.exe` SHA-256 与 mtime 前后一致；真实 `%USERPROFILE%\.gemini` mtime（2026-12-26T11:03:25Z）早于本轮测试未变化；沙箱进程清理干净 |

**本轮发现并修复（Minor，已闭环）**：主进程翻译模板 `Open {appName}`（`tray.menu.openApp`）是单词字面量模板，会把主进程辅助页（仅加载 `main.json`）中的 `Open in Code Search` 误匹配为 `打开 in Code Search`。修复：`patch/runtime/translator.js` v1.1.1 对单词字面量模板增加约束（占位符值不得以小写单词开头），`tests/translator.test.mjs` v1.0.2 新增回归用例（`Open Antigravity`→`打开 Antigravity`、`Open in Code Search` 与 `Open settings` 不误译、精确词条优先）；该轮 `npm run check` 13 套件 / 45 用例全绿（本轮加入回滚用例后为 14 套件 / 48 用例），沙箱重装后真实辅助页复核 `openIn: "Open in Code Search"`。

**未验证边界**：隔离新 profile 处于未登录引导流程，未进入设置页与已登录主界面（T-I18N-02/03/04、菜单点击行为、T-DOM-05 聊天区/动态内容）；未触发真实系统对话框（T-SHELL-01/02/03）、托盘点击/系统通知弹出（T-SHELL-04）、SSH/远程/设备授权/计算机使用问答（T-SHELL-06/07）；WSL 菜单项因本机安全策略阻止 `wsl.exe` 未真实触发（T-MENU-03）；故障注入（T-SAFE-01/04）与网络抓包（T-SAFE-02）在本轮（§2.3）未执行，已于 §2.7 补齐（真实 `zh-CN.json` 请求失败拦截未取得有效证据，T-SAFE-04 仍为部分）；第二轮加载遮罩探针因页面尚未就绪出现 `documentElement` 空值（临时脚本时序，非产品错误），加载遮罩结论以首轮有效探针为准。回滚用例 T-PAT-08/09、启动耗时对照 T-PERF-02 与模板静态扫描 T-DOM-06 已于 §2.4 补齐。

**已由 M1 PoC 实证的用例**（后续须转为可重复自动化或纳入手工验收记录）：

| 验证点 | 实测结果 | 证据文档 |
| --- | --- | --- |
| 官方 zh-CN 启用 | `document.documentElement.lang === "zh-CN"`；`chrome.i18n.getMessage("1116840515626027528") === "语言"`；主界面与设置页中文；`#appearance-language` 可见 | m1-feasibility §1.3 |
| 主进程菜单重建 | `File/Edit/View/Window` → `文件/编辑/视图/窗口`，子项全部中文；role 保留 | m1-feasibility §2 |
| 安装/幂等 | 首次安装写入补丁；再次安装返回 `already-patched` 且零写入 | m1-feasibility §3 |
| 模拟更新重打 | 2.43.1 → 2.43.2 原版替换后重打成功，备份刷新为新原版 | m1-feasibility §3 |
| 不兼容拒绝 | 3.0.0 且缺失锚点时返回 `incompatible`，原文件哈希不变（零写入） | m1-feasibility §3 |
| 卸载还原 | 从备份还原，`byteIdenticalToBackup: true`，SHA-256 与原版一致 | m1-feasibility §3 |
| DOM 翻译层 | 文本、`placeholder`、`title` 替换生效；空白保留；`data-agy-i18n-skip` 跳过生效 | m1-feasibility §4 |

### 2.4 M4 剩余可执行边界补齐（2026-12-26，本轮）

本批补齐 T-PAT-08/09、T-PERF-02 与 T-DOM-06 中无需登录态/桌面交互即可验证的部分；其余手工边界（已登录设置页、系统对话框/托盘/通知、SSH/远程/设备授权/计算机使用问答、故障注入与网络抓包）仍如实列在 §2.3 与 §6。

**1. 回滚与配置键保护（T-PAT-08/09，自动化）**

- `patch/src/install.mjs` v1.2.1 将 `writeWithRollback` 的依赖改为可注入（`atomicWriteFile` / `removeFileIfExists`，默认使用真实实现），用于在不暴露 CLI 绕过开关的前提下注入写入故障。
- 新增 `tests/cli-rollback.test.mjs`（v1.0.0，3 用例）：补丁后哈希校验失败自动回滚（退出码 12、沙箱 `app.asar` 恢复原哈希、备份/清单/临时文件清理、随后可重新安装成功并卸载还原）；备份哈希不符拒绝继续并回滚（退出码 12）；安装/卸载不改 `app_storage.json` 配置键（隔离 `APPDATA` 下文件字节不变，`manifest.configKeysChanged` 为 `[]`）。`npm run check` 全绿：**14 套件 / 48 用例**（validate：renderer-extra 197、main 270、glossary 30 术语 8 约定、whitelist 293 候选；`check:version` 通过）。

**2. 原版 vs `full` 补丁版启动耗时对照（T-PERF-02，沙箱实测）**

- 沙箱：`%LOCALAPPDATA%\Programs\antigravity` 完整复制两份到 `.tmp/m4-perf/antigravity`（原版，`app.asar` SHA-256 `8f9bc53c…7703d2`）与 `antigravity-patched`（对副本执行 `install --mode full`，产物 `92e3441a15872ee1f59c2d46fe8bf66ec781deba11d601526f453c1448e95b60`，清单 `modifiedFiles` 9 项）。
- 启动：两份沙箱 `Antigravity.exe` 分别使用独立隔离的 `USERPROFILE`/`HOME`/`APPDATA`/`LOCALAPPDATA` + `--user-data-dir` + `--remote-debugging-port` + `--remote-allow-origins=*`；CDP 轮询 Hub 页面，记录从 spawn 到页面文本稳定（连续 600 ms 不变）的耗时；原版取稳定英文引导页（`Welcome to Antigravity Continue with Google…`，`lang=en`），补丁版取稳定中文引导页（`欢迎使用 Antigravity 使用 Google 账号继续…`，`lang=zh-CN`）。每次结束按沙箱路径前缀清理进程（`remainingAfterKill=0`），真实安装目录与真实 `.gemini` 未被触碰。
- 结果（同一宿主机、CPU 持续 100% 负载由外部工具占用，计时存在 ±1 秒级噪声）：

| 场景 | 原版稳定耗时 | 补丁版稳定耗时 | 差值（补丁 − 原版） |
| --- | --- | --- | --- |
| 全新隔离 profile（首轮） | 11,550 ms | 11,160 ms | −390 ms |
| 持久隔离 profile 热启动第 1 组 | 8,814 ms | 8,178 ms | −636 ms |
| 持久隔离 profile 热启动第 2 组 | 10,425 ms | 9,066 ms | −1,359 ms |
| 持久隔离 profile 热启动第 3 组 | 9,056 ms | 8,189 ms | −867 ms |
| 持久隔离 profile 热启动第 4 组 | 8,690 ms | 7,765 ms | −925 ms |

- 结论：热启动中位数为原版 8,935 ms、补丁版 8,184 ms，补丁版未测得更慢（负差值视为高负载环境噪声，不归因于补丁收益）；**启动耗时增量 ≤1 秒（目标）满足，未观察到回归**。补充说明：全新 profile 在 45 秒截止下的多次尝试中曾出现 10～27 秒波动及 2 次 45 秒内未进入引导页（同一时段原版亦出现 2/3 次），故改用持久隔离 profile 的热启动做对照；常驻内存增量未单独计量（未验证）。
- 体积：原版 `app.asar` 8,688,903 字节 → `full` 补丁版 8,811,522 字节（+122,619 字节，约 +1.41%），备份存于工具数据目录之外。

**3. 单词字面量模板风险扫描（T-DOM-06，静态 + 单测）**

- `locales/zh-CN/main.json` 270 条中占位符模板（字面量 ≥4）共 74 条；其中单词字面量模板仅 1 条：`tray.menu.openApp`（`Open {appName}` → `打开 {appName}`），已由 `translator.js` v1.1.1 的「占位符值不得以小写单词开头」约束与 `tests/translator.test.mjs` 回归用例覆盖；最长字面量为 153 字符的长句模板；`renderer-extra.json` 仅为精确词典（无占位符模板），不参与模板匹配。
- 仍待执行：真实页面的聊天区/已登录主界面动态内容抽样（T-DOM-05 与 T-DOM-06 的引导页运行时段已于 §2.7 补齐，19/19 通过）；故障注入（T-SAFE-01/04）与网络抓包（T-SAFE-02）已于 §2.7 补齐（T-SAFE-04 真实请求失败部分未取得有效证据）。

### 2.5 高危运行时缺陷修复（1.0.2）

三项高危修复（base64 data URL 乱码、WebSocket 仅限回环、移除原生 `MenuItem` 的 `Proxy` 包装）及对应回归测试已归档至 `CHANGELOG.md` [1.0.2] 与 §6 用例表。

### 2.6 中低危加固与辅助审计/审校工具（1.0.3）

中低危加固（asar 边界校验复用、原子写入与日志脱敏、回滚容错与清单/卸载判定、CLI `--json` 错误输出）与辅助工具（`scripts/review-lexicon.mjs` 词库审校、`scripts/audit-boundaries.mjs` M4 边界静态审计）已归档至 `CHANGELOG.md` [1.0.3]，回归用例见 `tests/core-hardening.test.mjs`、`tests/cli-hardening.test.mjs`、`tests/cli-rollback-resilience.test.mjs`、`tests/lexicon-tools.test.mjs`。

### 2.7 故障注入、网络抓包与运行时 DOM 抽样（1.0.5，2026-12-28）

**环境与沙箱**：Windows 11 IoT Enterprise LTSC 2024 x64；Node v24.24.0；真实安装目录 `%LOCALAPPDATA%\Programs\antigravity`（真实 `app.asar` SHA-256 `8f9bc53c…7703d2`，测试结束时无残留 Antigravity/language_server 进程，E 盘可用空间已恢复）。因本轮 E 盘临时空间一度耗尽，沙箱改置于系统临时目录 `C:\Users\Admin\AppData\Local\Temp\agcn-safety`（`robocopy` 完整复制安装目录，退出码 1，7.5 秒；内含 `original.asar`、`patched.asar`、`variants\`、各场景独立 `profiles\`/`homes\` 与 `out\*.json` 证据），会话结束后整目录删除；真实安装目录与真实 `%USERPROFILE%\.gemini` 全程未触碰（`.gemini` mtime 前后均为 `2026-08-12T15:38:59.0727954Z`）。

**沙箱与采集方式**：每个场景独立 `USERPROFILE`/`HOME`/`APPDATA`/`LOCALAPPDATA` + `--user-data-dir` + `--remote-debugging-port` + `--remote-allow-origins=*`，启动前清除代理环境变量；CDP 开启 `Runtime/Page/Network`，采集 `Network.requestWillBeSent`、`webSocketCreated/FrameSent/FrameReceived`、`loadingFailed`、`Runtime.exceptionThrown`、`Network.getAllCookies`、页面 `document.cookie` 与 `localStorage`/`sessionStorage`（值仅记录长度与 SHA-256，不落盘明文）；按命令行含沙箱路径前缀清理进程。本次 `full` 补丁产物 `patched.asar` 为 8,815,518 字节、SHA-256 `02ff0676f97c83aeffb1c00f3bfedfb831929ced4ab37ca23307bbed5138c0cf`。**环境限制**：测试时段宿主机 CPU 持续 100% 负载（外部工具占用），无头隔离 profile 启动耗时 30～105 秒，个别场景应用在页面稳定后以退出码 `4294967295` 或 `0` 退出；期间 `powershell`/`tasklist`/`wsl.exe` 子进程被安全策略拦截（`spawn EPERM`），属测试环境噪声。

**故障变体**（由 `patch/src/asar.mjs` 在 `patched.asar` 基础上生成，仅用于沙箱）：

| 变体 | 构造 | 大小（字节） |
| --- | --- | --- |
| `v1-fault-all.asar` | `dist/preload.js` 内联主世界脚本替换为 `throw new Error("agcn-fault-injection-renderer")`；`dist/agy-i18n-main.js` 整体替换为 `throw new Error("agcn-fault-injection-main")` | 8,769,596 |
| `v2-dict-empty.asar` | 主世界脚本文本内 `var __agcnDict = {...}` 置为 `{}`；`agy-i18n-main.js` 的 `MAIN_PAIRS` 置为 `[]` | 8,781,657 |
| `v3-fallback-en.asar` | 主世界脚本仅保留 `renderer-dom.js` 段（去掉 flags/WebSocket 包装，即不注入 `enable-i18n`）且词典清空；`MAIN_PAIRS=[]` | 8,775,989 |
| `v4-menu-fault.asar` | `dist/agy-i18n-main-menu.js` 替换为 `patchMenu`/`patchTray`/`applyApplicationMenu` 均 throw 的模块（**已生成未运行**） | 8,808,550 |

**场景实测结果**：

| 场景 | 注入内容 | 稳定耗时 | 页面结果 | hooks（ws/dom） | 异常 | i18n 请求 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 原版全新 profile | `original.asar` | 39,939 ms（退出码 `4294967295`） | `/onboarding` `lang=en`，英文引导页 | false / false | 0 | `/i18n/en.json?v=ab5ba791` | 基线 |
| 2 补丁全新 profile + DOM 探针 | `patched.asar` | 38,694 ms | `/onboarding` `lang=zh-CN`，中文引导页「欢迎使用 Antigravity / 使用 Google 账号继续 / 使用企业 SSO / 遇到问题？请告诉我们」；加载遮罩页 `lang=zh-CN` | true / true | 0 | `/i18n/zh-CN.json?v=ab5ba791` | 通过 |
| 3 补丁独立新 profile | `patched.asar` | 45,047 ms | 同场景 2 | true / true | 0 | `/i18n/zh-CN.json` | 通过 |
| 4 全量注入抛错 | `v1-fault-all.asar` | 64,151 ms | `/onboarding` `lang=en`，英文引导页，无白屏 | false / false | 1（`Error: agcn-fault-injection-renderer`） | `/i18n/en.json` | T-SAFE-01 通过：注入失败回退英文正常启动 |
| 5 词典清空 | `v2-dict-empty.asar` | 68,665 ms | `/onboarding` `lang=zh-CN`，中文引导页（官方中文词库生效） | true / false（词典为空故 DOM 层未启用） | 0 | `/i18n/zh-CN.json` | T-SAFE-04 变体通过：无异常、无白屏 |
| 6 停用实验注入 + 清空词典 | `v3-fallback-en.asar` | 105,271 ms（退出码 `4294967295`，清理终止 2 进程） | `/onboarding` `lang=en`，英文引导页，无白屏；加载遮罩页仍 `lang=zh-CN`（主进程辅助页钩子未故障） | false / false | 0 | `/i18n/en.json` | T-SAFE-04 变体通过：回退官方 en |
| 7 / 7b 拦截 `zh-CN.json` 请求失败 | `patched.asar` + CDP `Fetch.failRequest`（仅匹配 `*zh-CN.json*`） | 103,410 ms / 308,089 ms，`stable:false` | 首轮无页面无请求；7b 仅 Document `http://127.0.0.1:49057/`，未发起 `/auth` 与 `/i18n/zh-CN.json`，页面 `lang=en` 正文长度为 0 | `/` 页 true / true | 1（`Uncaught (in promise) Error: Missing LS CSRF token cookie`） | 无（未发起） | **未取得有效证据**：应用本地服务未就绪，不计为通过 |

**网络抓包与存储核对（T-SAFE-02）**：

- 原版、补丁版与故障场景的请求主机集合一致：仅本机回环 `127.0.0.1:<port>` 与 `fonts.googleapis.com`、`fonts.gstatic.com`；无任何新增外部主机或第三方上报。
- WebSocket 均为本机回环 `ws://127.0.0.1:<port>/connect-websocket`；场景 2/3 帧统计为 sent 23～24 / received 39～41，**含 `enable-i18n` 的帧为 0**（原版 23/39，同样为 0）。
- `document.cookie` 为空（长度 0，SHA-256 `e3b0c442…`）、CDP 叠加 Cookie 0 个；`localStorage` 仅官方 `agy_session_csrf_token`（长度 36，各 profile 哈希不同属预期）、`sessionStorage` 空；补丁未新增任何存储键，未发现认证数据被改写。
- 运行时脚本静态审计（`patch/runtime/`）无 `XMLHttpRequest`、`fetch(`、`sendBeacon`、`document.cookie`、`localStorage`、`sessionStorage`、`indexedDB`、`Authorization`、`Bearer` 及 `http(s)://` 外链；仅 `renderer-flags.js` 对 `window.WebSocket` 做包装且 `isLoopbackUrl` 仅放行 `127.0.0.1`/`::1`/`localhost`。

**运行时 DOM 动态抽样（T-DOM-05/06，真实引导页 19/19 通过）**：通过 CDP `Runtime.evaluate` 在 `/onboarding` 页面执行合成与动态探针：

- 动态插入文本 `p1-insert-text` → `归档工作区`；属性 `p3-attr-placeholder` `System Settings` → `系统设置`、`p3-attr-title` `Open in Code Search` → `在代码搜索中打开`、`p3-attr-aria-label` → `归档工作区`；`p2-characterData`（`data` 赋值）`Render failed` → `渲染失败`；`p10-replaceChildren` → `复制轨迹 ID`（`MutationObserver` 覆盖 React 后续渲染）。
- 跳过规则均保持英文：`p4-pre-skip`、`p5-contenteditable-skip`、`p6-attr-skip`（`data-agy-i18n-skip`）、`p7-textarea-skip`、`p9-nested-skip` 保持 `Archive Workspace`；`p8-code-skip` 保持 `Render failed`。
- 不误译：`p11-sentence-unchanged`（整句未命中不改写）、`p12-partial-unchanged`（`Archive Workspace extra` 整节点不半翻译）、`p13-cjk-mixed-unchanged`（`我正在使用 Archive Workspace 工具` 中英混合不改）、`p14-template-unchanged`（`Open {appName}` 模板不误替换）、`p15-path-unchanged`（`C:\Users\Example\Archive Workspace` 路径不改）、`p16-brand-unchanged`（`Antigravity` 品牌名不改）。
- `p17-whitespace-preserved`：`  渲染失败  ` 首尾空白保留。

**真实目录与收尾核对**：测试后复核真实 `app.asar` `8f9bc53c…7703d2`、`Antigravity.exe` `ecaae62e…c5bca2cf`、`resources\bin\language_server.exe` `4983d9bd…7b58152674` 哈希未变，真实 `.gemini` mtime 未变；沙箱进程清理后无残留 Antigravity/language_server 进程；系统临时目录沙箱已整目录删除。

**结论与剩余边界**：

- T-SAFE-01 **已验证**（v1 全量注入抛错回退英文、无白屏/崩溃）；T-SAFE-02 **已验证**（抓包 + Cookie/存储不变 + 静态审计）；T-DOM-05/06 的**引导页运行时段**已验证（19/19），聊天区/已登录主界面动态内容仍待登录态；
- T-SAFE-04 **部分**：v2（词典清空）与 v3（停用实验注入并清空词典回退官方 `en`）两个变体均无白屏/异常，但真实 `zh-CN.json` 请求失败拦截场景（7/7b）因宿主机 100% 负载下应用本地服务未就绪未取得有效回退证据，待低负载环境复验（或标注未验证）；
- T-MENU-04 的 `v4-menu-fault.asar` 已生成但未运行（本轮未做菜单钩子抛错的真实应用降级验证）；T-SAFE-05 仍为部分（未做全量哈希对比，仅关键文件与 `.gemini` mtime 复核）。

## 3. 测试分层

| 层级 | 范围 | 方法 | 阶段 |
| --- | --- | --- | --- |
| L1 词库静态校验 | 补充词库条目、术语、白名单 | 校验脚本（见 §6.1） | M2 |
| L2 单元测试 | 注入脚本辅助函数、菜单字典映射、清单校验、状态判定 | 脚本/测试框架，合成输入 | M3 |
| L3 生命周期集成 | 安装/幂等/重打/不兼容/卸载/占用中止/备份校验 | 在临时目录复制 `app.asar` 与模拟新版/不兼容版，断言哈希与状态 | M3 |
| L4 沙箱端到端 | 官方中文启用、页面文案、菜单树、降级 | 完整复制安装目录 + 隔离数据目录启动沙箱 `Antigravity.exe`，通过 CDP 断言 DOM/语言与菜单 | M1 已手工/脚本验证；M3 自动化 |
| L5 手工验收 | 对话框、托盘、更新提示、向导、远程断连、SSH 问答、设备授权、计算机使用、guest 提示 | 按 §6.6 逐项触发并记录截图/结果 | M4 |
| L6 性能与安全 | 启动耗时增量、安装耗时、无外部请求、日志脱敏、注入失败降级 | 计时对比、网络抓包/日志检查、故障注入 | M4 |

## 4. 测试环境与数据准备

### 4.1 环境要求

- Windows 10/11 x64；基线 Antigravity `2.43.1`（Electron `44.9.1`）；
- 独立沙箱目录（`.tmp/` 下；若仓库所在磁盘空间不足，可临时改放系统临时目录下的独立目录并在当轮整目录删除，如 §2.7 的 1.0.5 回归），完整复制安装目录，禁止在真实 `%LOCALAPPDATA%\Programs\antigravity` 上执行写操作测试；
- 沙箱使用独立 profile，**必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`**，否则应用语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`（M4 已踩坑，见 §2.1）；避免污染真实登录态与会话（隔离新 profile 无登录态，应用停在校验/引导页；M1 沙箱启动到中文稳定耗时 8–17 秒，M4 实测 8.5～12.3 秒）；
- 记录真实安装目录关键文件（`app.asar` 等）的 SHA-256，测试结束复核未变化；
- 测试完毕清理 `.tmp/`；需长期保留的证据摘要写入文档或断言。

### 4.2 测试样本

| 样本 | 构造方式 | 用途 |
| --- | --- | --- |
| 基线原版 | 复制 2.43.1 的 `app.asar` | 正常安装、还原比对 |
| 补丁后版本 | 工具生成的补丁 `app.asar` | 幂等、卸载前置条件 |
| 模拟更新版 | 新版原版 `app.asar` 或 PoC 中构造的 2.43.2 原版 | 更新后重打 |
| 不兼容版 | 版本号 3.0.0 且删除 `setupApplicationMenu` 锚点的样本 | 安全拒绝零写入 |
| 损坏/占用场景 | 篡改备份哈希、运行中进程占用、只读目录 | 失败回滚与中止提示 |

> 应用原始文件属第三方软件，不得提交进仓库；CI 中使用合成夹具或跳过需要真实应用文件的用例。

## 5. 测试矩阵

| 维度 | 取值 |
| --- | --- |
| 系统显示语言 | `zh-CN`（自动中文）、`en-US`（默认英文，可手动切中文） |
| 应用状态 | 首次启动/已登录、已有旧 `app_storage.json`、应用运行中/未运行、自动更新前后 |
| 安装模式 | 最小启用（仅官方中文）、完整汉化（含主进程壳与补充词库） |
| 安装路径 | 默认 `%LOCALAPPDATA%\Programs\antigravity`、自定义路径（如支持） |
| 语言操作 | 跟随系统、手动选 zh-CN、切回 English、选系统默认、自动横幅「还原/关闭」 |

## 6. 核心用例清单

状态标记：`已验证`（M1 PoC 已实测）、`待实现`（M2/M3 编写自动化）、`待执行`（M4 手工/回归）。

### 6.1 词库静态校验（L1，M2 必须实现）

| 用例 | 校验内容 | 状态 |
| --- | --- | --- |
| T-LOC-01 | 键唯一且非空；必填字段（键、英文原文、中文译文、模块/位置、审校状态）齐全 | 已验证（`locale-validation.test.mjs`） |
| T-LOC-02 | 译文非空；除白名单外译文不得与英文完全相同 | 已验证（`locale-validation.test.mjs`） |
| T-LOC-03 | 占位符/变量集合（`{name}`、`{count}`、`$1`、`$NAME$` 等）与英文一致 | 已验证（`locale-validation.test.mjs`） |
| T-LOC-04 | 无非法控制字符、无整句未翻译残留、HTML 标签/快捷键文本一致 | 已验证（`locale-validation.test.mjs`） |
| T-LOC-05 | 覆盖官方词条的条目必须写明原因；术语与 `docs/glossary.md`/官方词条一致 | 已验证（`locale-validation.test.mjs`） |
| T-LOC-06 | 官方 `zh-CN.json` 键变化检测：报告受影响的自定义覆盖项 | 待实现 |

### 6.2 补丁生命周期（L3）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-PAT-01 | 全新安装：备份生成、清单写入、补丁后哈希 `patchedSha256` 与清单一致、`package.json` 版本保持 2.43.1 | 已验证（PoC + 沙箱集成 + M4 真实 2.43.1 副本） |
| T-PAT-02 | 幂等安装：再次安装返回 `already-patched`，文件与备份无变化 | 已验证（PoC + 沙箱集成 + M4） |
| T-PAT-03 | 更新后重打：模拟 2.43.2 原版替换后安装，返回 `repatch-after-update`，备份刷新为新原版并重打成功 | 已验证（PoC） |
| T-PAT-04 | 不兼容拒绝：3.0.0 或锚点缺失，返回 `incompatible`，原文件哈希不变（零写入），备份保留 | 已验证（PoC + 沙箱集成退出码 10） |
| T-PAT-05 | 卸载还原：还原后与备份逐字节一致（SHA-256 对齐） | 已验证（PoC + 沙箱集成 + M4 真实副本 restored） |
| T-PAT-06 | 卸载保护：应用已更新替换（当前哈希 ≠ `patchedSha256`）时仅清理过期清单/备份，不覆盖新版文件 | 已验证（沙箱集成 `cli-lifecycle.test.mjs`） |
| T-PAT-07 | 进程占用：Antigravity 运行中安装/卸载明确中止，不改文件、不强杀进程 | 已验证（M4：真实应用运行中沙箱安装退出码 11 且零写入） |
| T-PAT-08 | 失败回滚：临时写入/重命名失败或备份哈希不符时自动回滚，无半补丁状态 | 已验证（`tests/cli-rollback.test.mjs`：补丁后哈希校验失败自动回滚至原版、备份哈希不符拒绝继续并回滚，退出码 12、无残留，§2.4） |
| T-PAT-09 | 配置键回滚：不误删用户原有 `app_storage.json` 键；仅回滚工具引入的键 | 已验证（`tests/cli-rollback.test.mjs`：安装/卸载后隔离 `APPDATA` 下 `app_storage.json` 字节不变，清单 `configKeysChanged: []`，§2.4） |

### 6.3 官方 zh-CN 启用（L4）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-I18N-01 | zh-CN 系统启动后 `html lang="zh-CN"`，主界面/设置页中文，`chrome.i18n.getMessage` 返回中文 | 已验证（PoC + M4 真实页面，引导页中文；主界面/设置页见 PoC） |
| T-I18N-02 | 设置 → 外观 → 语言（`appearance-language`）可见，显示简体中文并可切换 | 已验证（PoC；M4 仅验证注入 hooks 与引导页，隔离 profile 未登录未进入设置页） |
| T-I18N-03 | 手动选 English 后界面恢复英文；选系统默认按系统语言解析；`agy.locale` 按预期写入/删除 | 待实现 |
| T-I18N-04 | 自动切换横幅显示中文，关闭/还原行为正常，`agy.i18n.autoLocaleBannerDismissed` 生效 | 待实现（横幅已观察到，交互待验） |
| T-I18N-05 | 仅注入 `enable-i18n`：不出现开发者设置页/环境信息等副作用 | 已验证（PoC 设计确认）；回归待执行 |

### 6.4 主进程菜单（L2/L4）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-MENU-01 | 菜单树回读：`File/Edit/View/Window` → `文件/编辑/视图/窗口`，所有可见子项中文 | 已验证（合成测试 `tests/full-menu.test.mjs` + 真实应用主进程菜单树，见 §2.3） |
| T-MENU-02 | role 型菜单项（quit/minimize/zoom/close/togglefullscreen 等）行为保留，accelerator 不变 | 已验证（合成测试 + 真实应用菜单树 role/accelerator 保留、9 个钩子包装，见 §2.3；真实点击触发未执行） |
| T-MENU-03 | 异步追加项（如 WSL 菜单）完成后同样被翻译，无中英混杂残留 | 部分：合成测试已验证（异步追加 WSL 菜单项重译）；真实应用 WSL 菜单未触发（本机安全策略阻止 `wsl.exe`） |
| T-MENU-04 | 主进程菜单重建异常时保留官方菜单，应用正常启动 | 部分：合成测试已验证（重建异常回退原菜单）；真实应用故障变体 `v4-menu-fault.asar` 已生成但未运行（§2.7） |

### 6.5 渲染层 DOM 翻译层（L3/L4）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-DOM-01 | 文本节点替换：`Provide Feedback` → `提供反馈` | 已验证（PoC 合成节点；M4 真实页面 `Archive Workspace`→`归档工作区`；`tests/runtime-injection.test.mjs`） |
| T-DOM-02 | 属性替换：`placeholder="Code Search"` → `代码搜索`；`title="System Settings"` → `系统设置`；`aria-label`/`alt` 同理 | 已验证（PoC + M4 真实页面 `placeholder/title` + 合成沙箱） |
| T-DOM-03 | 首尾空白保留：`"  Not connected  "` → `"  未连接  "` | 已验证（PoC + M4 真实页面 `"  Render failed  "`） |
| T-DOM-04 | 跳过规则：`SCRIPT/STYLE/NOSCRIPT/TEXTAREA/CODE/PRE`、`contenteditable="true"`、`[data-agy-i18n-skip]` 不替换 | 已验证（M4 真实页面 `data-agy-i18n-skip` 与 `<pre>` + 合成沙箱） |
| T-DOM-05 | 动态渲染：React 后续渲染与提示条被 `MutationObserver` 覆盖；聊天区/输入区/代码块用户内容不被误译 | 已验证（引导页运行时段）：合成沙箱 + 真实引导页 19 项动态探针全部通过（动态插入、`characterData`、`replaceChildren`、跳过规则、中英混合不误译，§2.7）；聊天区/已登录主界面仍待登录态抽样 |
| T-DOM-06 | 模板/插值句规则准确匹配，不出现误替换或残留占位符 | 已验证（引导页运行时段 + 静态）：已修复 `Open {appName}` 模板误伤 `Open in Code Search` 并加回归单测（§2.3）；静态扫描 `main.json` 74 条模板中仅 1 条单词字面量模板（已加约束），渲染层词典无模板（§2.4）；真实引导页模板 `Open {appName}`/整句/半句/路径/品牌不误替换，19/19 通过（§2.7）；聊天区/已登录主界面仍待登录态抽样 |

### 6.6 主进程壳与辅助页面（L5，M4；`full` 模式已实现）

`minimal` 模式不改主进程壳；`full` 模式已由合成测试与真实 asar 副本沙箱验证，以下用例的真实应用交互验收待 T-M4-01 执行：

| 用例 | 覆盖范围 | 状态 |
| --- | --- | --- |
| T-SHELL-01 | 退出确认对话框（标题/正文/按钮/默认按钮/取消语义） | 合成测试已验证（`tests/full-shell.test.mjs`）；真实应用待执行 |
| T-SHELL-02 | 更新相关菜单与对话框（检查更新/下载/重启更新/无更新/失败提示） | 合成测试已验证（更新相关对话框与按钮）；真实应用待执行 |
| T-SHELL-03 | 启动错误框（Binary not found / Startup failed / WSL setup failed）与 WSL 提示 | 合成测试已验证（三类错误框与 WSL 提示）；真实应用待执行 |
| T-SHELL-04 | 托盘菜单与提示（数量单复数处理、确认/权限提示、停止/审核操作、状态不变） | 部分：合成测试验证托盘提示/菜单（`tests/full-menu.test.mjs`）与通知标题字面量替换（`tests/full-build.test.mjs`）；真实应用通知/菜单待执行 |
| T-SHELL-05 | 辅助页面：IDE 安装向导、启动预配/加载遮罩、远程断连页、`<html lang="zh-CN">` 与布局拖拽行为 | 部分：合成测试已验证；真实应用已验证加载遮罩中文按钮与主进程 `data:text/html` 辅助页翻译（`lang="zh-CN"`、向导段落、在本地重新打开、最小化、Open in Code Search 不误译，见 §2.3）；远程断连页/完整向导交互未触发 |
| T-SHELL-06 | SSH/远程主机问答、设备连接授权、guest 对话框：标题/标签/按钮/错误中文，字段类型与提交逻辑不变 | 待执行 |
| T-SHELL-07 | 计算机使用权限引导与浮层：流程不变，产品名/设备名/路径原样保留 | 待执行 |

### 6.7 性能与安全（L6）

| 用例 | 指标或期望 | 状态 |
| --- | --- | --- |
| T-PERF-01 | 补丁安装/卸载耗时 ≤30 秒（普通 SSD） | 已验证（沙箱安装 926 ms，卸载约 2 秒，远低于 30 秒） |
| T-PERF-02 | 相对原版启动时间增量 ≤1 秒；常驻内存增量可忽略；安装体积无显著增大（备份除外） | 已验证（条件通过，§2.4）：同一宿主机对照原版与 `full` 补丁版沙箱，全新 profile 稳定耗时 11,550 ms vs 11,160 ms，持久 profile 热启动 4 组中位数 8,935 ms vs 8,184 ms，补丁版未测得更慢（增量 ≤1 秒满足，差值受 CPU 100% 高负载噪声影响不归因于补丁）；常驻内存增量未单独计量（未验证）；`app.asar` 8,688,903 → 8,811,522 字节（+122,619 字节，约 +1.41%） |
| T-SAFE-01 | 注入脚本失效时应用仍以英文正常启动，无白屏/崩溃 | 已验证（§2.7：`v1-fault-all` 主世界与 main 注入均抛错，应用以 `lang=en` 稳定进入英文引导页，无白屏，仅 1 条预期注入异常） |
| T-SAFE-02 | 注入不发起外部网络请求，不修改 Cookie/Token/认证数据 | 已验证（§2.7：CDP 抓包原版/补丁/故障场景请求主机一致，仅回环与 `fonts.googleapis.com`/`fonts.gstatic.com`；WS 仅回环、含 `enable-i18n` 帧 0；Cookie 为空、叠层 0 个、`localStorage` 仅官方 `agy_session_csrf_token`、无新增键；运行时脚本静态审计无网络/存储 API） |
| T-SAFE-03 | 工具日志不包含账号/Cookie/Token 等敏感信息 | 已验证（`tests/runtime-injection.test.mjs` 日志脱敏断言；工具日志仅记录状态与哈希） |
| T-SAFE-04 | 词库请求失败回退官方 `en`，不白屏 | 部分（§2.7）：变体 `v2-dict-empty`（官方中文正常、DOM 扩展停用、无异常）与 `v3-fallback-en`（停用实验注入并清空词典，回退官方 `en`、无白屏）通过；真实 `zh-CN.json` 请求失败拦截（7/7b）因高负载下应用本地服务未就绪未取得有效证据，待低负载复验 |
| T-SAFE-05 | 全流程无用户会话/项目数据改动 | 部分：工具不改用户数据，真实安装目录三文件哈希一致，`full` 隔离沙箱前后真实 `.gemini` mtime 未变（§2.3、§2.7）；但首次沙箱因未隔离 `USERPROFILE` 曾留下文件（§2.1），全量哈希对比未做 |

## 7. 验收标准

指标与功能验收清单以 `docs/requirements.md` §7.1～§7.2 为准（官方词条完整率、占位符一致性、备份还原校验、启动性能增量、安装/卸载耗时等）；本文 §6 记录各用例的验证状态。

## 8. 测试执行与记录

1. 执行前记录：测试日期、环境（OS/应用版本/Electron 版本）、工具版本、用例编号。
2. 每个用例记录：输入/步骤、期望、实际结果、证据（命令输出摘要/哈希/CDP 断言/截图）、结论（通过/失败/阻塞）。
3. 哈希一律记录完整或可对比的前后缀；沙箱验证前后都记录真实安装目录哈希。
4. 失败用例保留最小复现步骤与日志摘要；**不得修改预期来掩盖失败**。
5. 测试结束清理 `.tmp/` 中本轮临时文件；需要保留的证据转为文档摘要或测试断言。
6. 测试通过后按 `docs/development.md` §10 更新 CHANGELOG 与相关文档状态。

## 9. 缺陷分级与反馈

| 级别 | 定义 | 示例 |
| --- | --- | --- |
| Blocker | 导致应用无法启动/白屏、数据损坏、无法还原 | 注入异常致启动崩溃；还原后哈希不一致 |
| Critical | 核心功能破坏或安全问题 | 登录/会话异常；修改用户原有配置；误写新版原版文件 |
| Major | 主要界面汉化缺失或关键流程错误 | 菜单仍大段英文；对话框按钮语义错误；不兼容版本被误写 |
| Minor | 局部文案/体验问题 | 个别词条未译、术语不统一、截断错位 |

反馈缺陷时请附 `docs/usage.md` §5.2 所列信息，禁止包含敏感数据。

## 10. CI 配置

- 运行环境：GitHub Actions `windows-latest`（Node 20），工作流 `.github/workflows/ci.yml`；触发为 `push` / `pull_request` 到 `main` / `develop`（`permissions: contents: read`、按分支取消过期运行、15 分钟超时）。
- 门禁步骤：`actions/checkout@v4` → `actions/setup-node@v4`（Node 20）→ `npm run check`（`validate → check:version → check:boundaries → node scripts/run-tests.mjs`，24 套件 / 71 用例）→ `node patch/cli.mjs --version` → `npm run build:patch` 并上传构建产物与报告。
- 版本一致性：`scripts/check-version.mjs` 以 `VERSION` 与 `package.json` 为基准，核对 README 徽章/当前状态标题、`CHANGELOG.md` 对应版本小节、关键文档版本示例与工作流步骤。
- 补丁构建门禁：`npm run build:patch` 以 `tests/helpers/asar-fixture.mjs` 合成夹具验证 `minimal`/`full` 构建与 CLI 生命周期，输出 `dist/build-report.json` 与 `dist/antigravity-cn-v<版本>-source.zip`；产物不含 Antigravity 官方文件，写入 `dist/` 并 gitignore。
- 标签发布：`.github/workflows/release.yml` 在 `push tag v*` 时校验标签与 `VERSION` 一致、运行全量门禁与构建，通过 `softprops/action-gh-release@v2` 上传源码 zip 与构建报告。
- 需要真实应用的沙箱端到端与手工验收（T-I18N/T-MENU/T-DOM 真实页面/T-SHELL/故障注入等）不在 CI 执行，由 T-M4-01 跟踪并记录在本文。
