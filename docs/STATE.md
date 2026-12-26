# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v1.8 |
| 日期 | 2026-12-26 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |

## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`0.9.0` 预发布**（`VERSION`/`package.json` 未改，不发布、不打 tag）。M0/M1/M2 已完成（M2 词条待人工终审）；M3 全部完成：`minimal` 与 `full` 模式均已落地；M4 `minimal` 真实应用 CDP 沙箱回归、发布材料与文档定稿完成，剩余真实应用端到端与手工验收（T-M4-01）及持续维护（T-M5-01）。
- 本轮（T-M3-05）完成：
  1. **`full` 模式主进程壳层实现**：新增 `patch/runtime/agy-i18n-main.js`（入口，内联主进程词条 270 条）、`main-menu.js`（`Menu.buildFromTemplate`/`setApplicationMenu` 翻译重建与重入/回退保护、role 无 label 项按 `ROLE_LABELS` 翻译、`click` 经 `Proxy` 回传英文 label、`Tray.setToolTip` 括号模板与 `Tray.setContextMenu` 原地翻译）、`main-shell.js`（`dialog.showErrorBox/showMessageBox/showMessageBoxSync/showOpenDialog/showSaveDialog` 选项翻译、`BrowserWindow.prototype.loadURL`/`web-contents-created`/`getAllWebContents` 的 `data:text/html` 辅助页面翻译并写 `lang="zh-CN"`、`executeJavaScript` 写入 `#status` 的动态状态翻译）；`patch/runtime/translator.js` v1.1.0 支持含内联标签的整句 innerHTML 匹配。
  2. **构建与安装编排**：`patch/src/inject-build.mjs` v1.2.0（`buildMainShellScript`、`injectMainShell` 唯一锚点校验、full 额外写入 3 个主进程模块与两处锚点调用、调用 `applyMainLiterals`）；新增 `patch/src/main-literals.mjs`（v1.0.0，按 `main.json` 定点替换 `dist/computer/computerTray.js` 通知标题与 `dist/computer/desktopTrayController.js` 状态文案，目标文件/字面量缺失或重复即 `incompatible` 退出码 10）；`patch/src/install.mjs` v1.2.0（`FULL_FILES` 9 项、full 锚点唯一性校验、模式切换要求先卸载退出码 1）；`patch/cli.mjs` v1.1.0（允许 `--mode full`）；`manifests/baseline-2.43.1.json` 新增 `mainJsEarlyHook`；`patch/src/inspect.mjs` v1.1.0（full 诊断校验两处注入标记，`anchorsOk`）。
  3. **测试**：新增 `tests/full-build.test.mjs`、`full-menu.test.mjs`、`full-shell.test.mjs`、`main-literals.test.mjs` 与夹具 `tests/helpers/main-runtime.mjs`、`asar-fixture.mjs`；`npm run check` 全绿 **13 套件 / 44 用例**（原 7 套件 / 27 用例）。
  4. **真实 2.43.1 asar 副本沙箱验证**（仅复制 `app.asar` 到 `.tmp/`，未启动应用、未触碰真实安装目录）：full 安装 370 ms，`status: patched`、`mode: full`、`modifiedFiles` 9 项，产物 8,811,033 字节、两处钩子各 1 处、3 个模块无 `/*__AGCN_` 残留且 `vm.Script` 语法合法、通知标题与托盘状态字面量已替换；重复安装 `already-patched` 且哈希稳定；`diagnose` `anchorsOk=true`、`detectedVersion=2.43.1`；卸载 `restored` 且 SHA-256 还原 `8f9bc53c…7703d2`；真实 `app.asar` 哈希前后一致。证据见 `docs/testing.md` §2.2。
  5. **文档同步**：`docs/TASKS.md`（移除已完成 T-M3-05）、`docs/STATE.md`（本文件）、`docs/architecture.md` v1.3、`docs/testing.md` v1.2（新增 §2.2）、`docs/install-deploy.md` v1.3、`docs/usage.md` v1.2、`docs/faq.md` v1.2、`docs/requirements.md` v1.3、`docs/README.md` v1.4、`README.md`、`PROMPT.md` v1.3 与 `CHANGELOG.md`，同步 `full` 已实现与 13 套件 / 44 用例口径。
- 本轮改动已按用户要求做本地 commit（不 push）；HEAD 提交见 `git log -1`。
- 停点：`full` 模式代码、合成测试与真实 asar 副本沙箱验证完成；**尚未在真实 Antigravity 应用中启动验证 `full` 模式**（T-M4-01 真实应用 T-MENU/T-SHELL 验收待执行）；T-M2-01 词库人工终审受阻；`.tmp/tm3/` 本轮临时脚本与沙箱数据已清理（`.tmp/m3/` 为早期会话取证副本，保留未动）。

## 2. 下一步

按 `docs/TASKS.md` 第一条未阻塞任务推进：**T-M4-01 真实应用端到端回归与手工验收（剩余部分）**——先在 `.tmp/` 完整沙箱副本中安装 `full` 模式并启动真实 Antigravity（隔离 `USERPROFILE/HOME/APPDATA/LOCALAPPDATA` 与 `--user-data-dir`），逐项验证 T-MENU/T-SHELL、T-I18N-02/03/04、T-DOM-05/06、T-PERF-02、T-SAFE-01/02/04 与已登录 profile；随后维护 T-M5-01。开始前先实查 `git status`、`git log`、版本号并跑 `npm run check` 确认基线。另需用户确认：T-M2-01 审校责任人/流程；是否按「人工验收通过」后再升 `1.0.0`。

## 3. 已知坑与约束

- **验收基线**：`npm run check` 全绿（**13 套件 / 44 用例**，约 4–9 秒）；`package.json` 的 `test` 脚本为 `node --test "tests/*.test.mjs"`，本机 Node 24 不接受 `node --test tests` 目录参数。
- **真实基线实测（2.43.1）**：本机 `%LOCALAPPDATA%\Programs\antigravity\resources\app.asar` 大小 8,688,903，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`dist/main.js` 锚点为 `const electron_1 = require("electron");`（line 38）与 `(0, menu_1.setupApplicationMenu)(url);`（line 785），均唯一；`dist/preload.js` 含 `webFrame`。
- **full 模式注入与钩子**：`dist/main.js` 早锚点后追加 `require("./agy-i18n-main.js").install()`，菜单锚点后追加 `applyMenu()`；新增 `dist/agy-i18n-main.js`、`-main-menu.js`、`-main-shell.js`；重复注入由锚点后标记检测拒绝。`patch/src/main-literals.mjs` 对 `dist/computer/computerTray.js`（2 处通知标题）与 `dist/computer/desktopTrayController.js`（4 处 `STATUS_TEXT`）做精确字面量替换，缺失/重复/译文含引号即 `incompatible` 拒绝写入；新增或改动字面量需同步 `main-literals.mjs` 与合成夹具 `tests/helpers/asar-fixture.mjs`。
- **full 模式覆盖边界**：主进程菜单/托盘/对话框/辅助 HTML 页面/预配状态由运行时钩子与字面量替换覆盖；渲染层发起的 `ipcMain.handle('notification:send', ...)` 通知标题来自渲染层传入内容（不改主进程壳文案）；真实应用中的显示效果尚未逐项验收（合成测试与 asar 副本验证不等同真实应用 UI 验收）。
- **preload sandbox 约束**：Electron Hub 窗口默认 sandbox preload，**不能 `require` 相对模块**；`dist/preload.js` 装载片段把 `buildRendererScript` 结果以 `JSON.stringify` 字面量内联，通过 `webFrame.executeJavaScript` 注入主世界。修改注入模板后务必复跑 `tests/runtime-contract.test.mjs`。
- **构建标记替换陷阱（已修）**：`inject-build.mjs` 必须连同占位默认字面量成对替换，否则残留占位符导致语法错误；测试含 `vm.Script` 语法断言防回归。
- **沙箱隔离要求**：真实应用运行中 CLI 按进程名检测会拦截写入（退出码 11，预期行为）；沙箱测试通过 `main(argv, deps)` 注入空进程检测，`--install-dir` 必须指向 `.tmp/` 副本。启动沙箱 `Antigravity.exe` 时**必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`**，否则语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`。
- **发布决策（2026-12-26 用户确认）**：MIT 许可；仅 GitHub 仓库/Release 分发（不发布 npm 公共包）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`（其他版本 `incompatible` 零写入拒绝）；版本 `0.9.0` 预发布，人工验收通过后再升 `1.0.0`。
- **词库状态**：`locales/zh-CN/` 四份文件全部通过 `npm run validate`，条目为 `ai-reviewed`，待人工终审（T-M2-01，受阻）；词条 197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：会话级临时脚本/沙箱数据统一放 `.tmp/` 并清理；仓库根不得散落临时文件；`.tmp/m3/` 为早期会话取证副本（未动）。

## 4. 验收命令实测记录（2026-12-26）

```text
$ npm run check
（validate 通过：renderer-extra 197、main 270、glossary 30 术语 8 约定、whitelist 293 候选）
ℹ tests 44
ℹ suites 13
ℹ pass 44
ℹ fail 0

$ node patch/cli.mjs --version
0.9.0

$ node --check patch/cli.mjs patch/src/*.mjs scripts/*.mjs patch/runtime/*.js
全部通过（无输出）

$ 真实 2.43.1 asar 副本完整沙箱（仅复制 app.asar，未启动应用）
full install: 0 {status: 'patched', appVersion: '2.43.1', mode: 'full', modifiedFiles: 9 项, ms: 370}
patched asar: {bytes: 8811033, patchedHash: 'f9b67ed3f11b24e6', hooks: {install: 1, applyMenu: 1}, modules 占位符 0, literals: {notificationTitles: true, trayStatus: true}}
repeat install: 0 already-patched hashStable= true
diagnose: 0 anchorsOk= true detectedVersion= 2.43.1 mode= full
uninstall: 0 restored restoredToOriginal= true
real asar unchanged: true 8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2
```
