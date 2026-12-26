# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v1.9 |
| 日期 | 2026-12-26 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |


## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`1.0.0` 正式版**（`VERSION`/`package.json` 已升级，2026-12-26 打标签 `v1.0.0` 并发布 GitHub Release）。M0/M1/M2/M3 已完成（M2 词条仍为 `ai-reviewed`，人工终审 T-M2-01 受阻）；M4 核心回归与首个正式版发布完成；T-M4-01 剩余真实人工边界与 T-M5-01 持续维护保留在 `docs/TASKS.md`。
- 本轮完成（2026-12-26 真实应用回归与 1.0.0 发布）：
  1. **真实应用隔离沙箱回归（`full` 模式）**：完整安装目录副本到 `.tmp/release-test/antigravity`（真实原版 `app.asar` SHA-256 `8f9bc53c…7703d2`），隔离 `USERPROFILE/HOME/APPDATA/LOCALAPPDATA` + `--user-data-dir` 并以 `--remote-debugging-port`/`--inspect` 启动沙箱 `Antigravity.exe`；实测加载遮罩中文按钮、Hub `/onboarding` 页 `lang=zh-CN`/中文引导文案/`chrome.i18n.getMessage=语言`/`ws+dom` hooks、DOM 探针全部通过，主进程菜单树中文且 role/accelerator 保持，9 个钩子方法均已包装，主进程辅助页向导/最小化/在本地重新打开译文正确。详见 `docs/testing.md` §2.3。
  2. **生命周期复验**：修复后沙箱 `full` 安装 252 ms、产物 8,811,522 字节（SHA-256 `92e3441a15872ee1f59c2d46fe8bf66ec781deba11d601526f453c1448e95b60`）、重复安装 `already-patched` 哈希稳定、`diagnose anchorsOk=true`、卸载 214/123 ms `restored` 回原哈希、再次卸载退出码 14、运行中 CLI 安装/卸载退出码 11 且零写入；真实安装目录三文件哈希与真实 `.gemini` 时间未变化。
  3. **发现并修复模板误伤（Minor）**：`patch/runtime/translator.js` v1.1.1 对单词字面量模板（如 `Open {appName}`）限制占位符值不得以小写单词开头，避免主进程辅助页 `Open in Code Search` 被误译为「打开 in Code Search」（渲染层精确词条仍为「在代码搜索中打开」）；`tests/translator.test.mjs` v1.0.2 增加回归用例。
  4. **版本与文档发布同步**：`VERSION`/`package.json` `0.9.0` → `1.0.0`；README 徽章/状态/测试数、`CHANGELOG.md` 归档 `[1.0.0] - 2026-12-26`、`docs/*` 各文档头部版本与 1.0.0 口径、`docs/TASKS.md` v1.7、`docs/STATE.md` v1.9（本文件）、`PROMPT.md` v1.4 与 `.github/` 社区文件版本/用例数同步；`npm run check` 全绿 **13 套件 / 45 用例**。
- 停点：`1.0.0` 已发布；未逐项验证的人工边界（已登录 profile 设置页、系统对话框、托盘点击、故障注入/抓包、原版启动对照、回滚用例）已在 `docs/testing.md` §2.3/§6 与 `docs/TASKS.md` T-M4-01 如实登记，不宣称全部手工验收通过。`.tmp/release-test/` 临时脚本与沙箱数据已清理；`.tmp/m3/` 为早期会话取证副本（保留未动）。

## 2. 下一步

按 `docs/TASKS.md` 未完成项推进：真实人工边界验收（T-M4-01 剩余项，需登录态/桌面交互或额外环境）与 T-M5-01 持续维护。另需用户确认：T-M2-01 词库人工终审责任与流程。开始前先实查 `git status`、`git log`、`VERSION`/`package.json` 并跑 `npm run check` 确认基线。

## 3. 已知坑与约束

- **验收基线**：`npm run check` 全绿（**13 套件 / 45 用例**，约 5 秒）；`package.json` 的 `test` 脚本为 `node --test "tests/*.test.mjs"`，本机 Node 24 不接受 `node --test tests` 目录参数。
- **真实基线实测（2.43.1）**：真实 `%LOCALAPPDATA%\Programs\antigravity\resources\app.asar` 大小 8,688,903，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`Antigravity.exe` `ecaae62e…c5bca2cf`；`language_server.exe` `4983d9bd…7b58152674`；`dist/main.js` 两处唯一锚点。
- **full 模式注入与钩子**：`dist/main.js` 早锚点后追加 `require("./agy-i18n-main.js").install()`，菜单锚点后追加 `applyMenu()`；新增 `dist/agy-i18n-main.js`、`-main-menu.js`、`-main-shell.js`；`patch/src/main-literals.mjs` 定点替换通知标题与托盘状态字面量（目标缺失/重复拒绝写入）。
- **单词字面量模板约束**：`translator.js` 对字面量仅单个英文单词的模板限制占位符值不得以小写单词开头（防止 `Open {appName}` 误吞 `Open in Code Search`）；新增此类模板或改匹配规则须同步 `tests/translator.test.mjs` 回归用例。
- **preload sandbox 约束**：Electron Hub 窗口默认 sandbox preload **不能 `require` 相对模块**；`dist/preload.js` 内联主世界脚本，修改后复跑 `tests/runtime-contract.test.mjs`。
- **沙箱隔离要求**：真实应用运行中 CLI 按进程名检测会拦截写入（退出码 11）；启动沙箱 `Antigravity.exe` **必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`**，否则语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`。
- **发布决策（2026-12-26 用户确认）**：MIT 许可；仅 GitHub 仓库/Release 分发（不发布 npm 公共包）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`；首个正式版本 `1.0.0` 已发布。
- **词库状态**：`locales/zh-CN/` 四份文件全部通过 `npm run validate`，条目为 `ai-reviewed`，待人工终审（T-M2-01，受阻）；词条 197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：会话级临时脚本/沙箱数据统一放 `.tmp/` 并清理；仓库根不得散落临时文件；`.tmp/m3/` 为早期会话取证副本（未动）。

## 4. 验收命令实测记录（2026-12-26 发版前）

```text
$ npm run check
（validate 通过：renderer-extra 197、main 270、glossary 30 术语 8 约定、whitelist 293 候选）
ℹ tests 45
ℹ suites 13
ℹ pass 45
ℹ fail 0

$ node patch/cli.mjs --version
1.0.0

$ 真实 2.43.1 asar 沙箱 full 生命周期（安装/幂等/诊断/卸载）
install --mode full: 0 patched mode=full appVersion=2.43.1 ms=252
patched asar: 8811522 bytes sha256=92e3441a15872ee1f59c2d46fe8bf66ec781deba11d601526f453c1448e95b60
repeat install: 0 already-patched hashStable=true
diagnose: 0 anchorsOk=true detectedVersion=2.43.1 mode=full
uninstall: 0 restored 123–214ms restoredHash=8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2
uninstall again: 14；运行中 CLI install/uninstall: 11 且哈希不变

$ 真实应用隔离沙箱（full）：见 docs/testing.md §2.3
Hub 引导页 lang=zh-CN，chrome.i18n.getMessage=语言，wsHook/domHook=true，页面错误 0；
主菜单 文件/编辑/视图/窗口 全部中文且 role/accelerator 保留；辅助页 openIn="Open in Code Search"（修复后）
```
