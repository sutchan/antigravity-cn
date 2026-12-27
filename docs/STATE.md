# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v2.2 |
| 日期 | 2026-12-26 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |


## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`1.0.2` 正式版**（`VERSION`/`package.json` 已升级，2026-12-26；`1.0.1` 构建/发布工作流与 `1.0.0` 首个正式版已发布 GitHub Release）。M0/M1/M2/M3 已完成（M2 词条仍为 `ai-reviewed`，人工终审 T-M2-01 受阻）；M4 核心回归、剩余可执行边界（T-PAT-08/09、T-PERF-02、T-DOM-06 静态扫描）、GitHub Actions CI 与构建/标签发布工作流已完成；仍属人工边界的项与 T-M5-01 保留在 `docs/TASKS.md`。
- 上一轮（2026-12-26 CI 与剩余可执行边界）：
  1. **GitHub Actions CI（已推送并远端通过）**：新增 `.github/workflows/ci.yml`（`push`/`pull_request` 到 `main`/`develop`，`windows-latest`、Node 20，`permissions: contents: read`，concurrency 取消旧运行，timeout 15 分钟），执行 `npm run check` 与 `node patch/cli.mjs --version`。推送 `ff9d05b` 后首轮运行 `52076687249` 失败：Node 20 不展开带引号的 `tests/*.test.mjs` glob（`Could not find 'D:\a\...\tests\*.test.mjs'`）；新增 `scripts/run-tests.mjs` 收集测试文件并以显式列表调用 `node --test`（`package.json` 的 `test` 脚本改为 `node scripts/run-tests.mjs`），提交 `436c34f` 推送后运行 `52076913911` 全部步骤 success（版本一致性与全量门禁、核对 CLI 版本均通过）。
  2. **版本一致性检查**：新增 `scripts/check-version.mjs`（`npm run check:version`），以 `VERSION`/`package.json` 为基准核对 README 徽章与当前状态标题、`CHANGELOG.md` 版本小节、`docs/install-deploy.md`/`docs/usage.md`/`docs/architecture.md` 关键版本示例；`npm run check` 改为 `validate → check:version → test`。
  3. **回滚与配置键用例（T-PAT-08/09）**：`patch/src/install.mjs` v1.2.1 为 `writeWithRollback` 增加可注入原子写入/清理依赖（默认真实实现）；新增 `tests/cli-rollback.test.mjs`（3 用例）验证补丁后哈希失败自动回滚、备份哈希不符拒绝继续并回滚、安装/卸载不改 `app_storage.json` 配置键（`configKeysChanged: []`）。
  4. **启动耗时对照（T-PERF-02）**：在 `.tmp/m4-perf/` 沙箱副本对比原版与 `full` 补丁版启动（隔离 `USERPROFILE/HOME/APPDATA/LOCALAPPDATA` + `--user-data-dir` + CDP 轮询至页面文本稳定）：全新 profile 11,550 ms vs 11,160 ms；持久 profile 热启动 4 组 8,814/10,425/9,056/8,690 ms vs 8,178/9,066/8,189/7,765 ms（中位数 8,935 vs 8,184 ms），补丁版未测得更慢，增量 ≤1 秒目标满足（宿主机 CPU 100% 负载，差值视为噪声，不归因于补丁收益）；`app.asar` 8,688,903 → 8,811,522 字节（+122,619 字节，约 +1.41%）；常驻内存增量未单独计量（未验证）。证据见 `docs/testing.md` §2.4。
  5. **模板风险静态扫描（T-DOM-06）**：`main.json` 270 条中含 74 条占位符模板（字面量 ≥4），单词字面量模板仅 `tray.menu.openApp`（`Open {appName}`，已受 v1.1.1 约束保护）；`renderer-extra.json` 为精确词典无模板。
  6. **文档同步**：测试计数全仓更新为 **14 套件 / 48 用例**，`README.md`、`docs/testing.md` v1.4（新增 §2.4、重写 §10 CI 现状）、`docs/README.md` v1.7、`docs/install-deploy.md` v1.5、`docs/development.md` v1.3、`PROMPT.md` v1.5、`docs/TASKS.md` v1.8、`docs/STATE.md` v2.0（本文件）、`.github/CONTRIBUTING.md`、`.github/pull_request_template.md`、`CHANGELOG.md [Unreleased]`。
  7. **GitHub 工作流构建与版本升级至 1.0.1**：新增 `scripts/build-patch.mjs`、`scripts/build-patch-verify.mjs`、`scripts/zip.mjs`（`npm run build:patch`），基于合成夹具校验 minimal/full 构建、语法、锚点与 CLI 生命周期并输出 `dist/build-report.json` 与源码 zip；`ci.yml` 增加构建门禁与产物上传，新增 `release.yml` 在 `push tag v*` 时校验版本并自动发布 Release 资产；`VERSION`、`package.json` 与全仓当前版本口径同步 `1.0.1`，`check-version.mjs` 增加工作流门禁校验。提交 `12c9fb5`、`d9cbe48`、`74ac2f0` 与标签 `v1.0.1` 推送远端后，CI run `52130393223` success（artifact `antigravity-cn-build-52130393223`，249671 B），Release run `52130409859` success（Release `v1.0.1` 资产：`antigravity-cn-v1.0.1-source.zip` 253464 B、`build-report.json` 2211 B）。
- 本轮完成（2026-12-26 高危运行时缺陷修复，1.0.2）：
  1. **base64 data URL 乱码修复**：`patch/runtime/translator.js` v1.2.0 + 新增 `patch/runtime/translator-html.js` v1.0.1，`translateDataUrl` 的 `;base64` 分支改用纯 JS UTF-8 base64 往返编解码（无 `Buffer` 环境同样生效），HTML 段由 `buildTranslatorScript` 构建期内联；`tests/translator.test.mjs` v1.0.3 与 `tests/runtime-contract.test.mjs` v1.0.3 补回归。
  2. **WebSocket 仅限回环**：`patch/runtime/renderer-flags.js` v1.0.2 只包装 `127.0.0.1`/`[::1]`/`::1`/`localhost` 的 `ws:`/`wss:`，远端连接直接返回原生实例；`tests/runtime-injection.test.mjs` v1.0.2 补回归。
  3. **MenuItem Proxy 风险修复**：`patch/runtime/main-menu.js` v1.0.1 移除 `Proxy`，改为临时换回英文 `label` 并在 `finally` 恢复；`setToolTip` 非字符串透传；文件精简至 200 行内；新增 `tests/full-menu-native.test.mjs`（2 用例）。
  4. **版本与文档同步**：`VERSION`/`package.json` 升至 `1.0.2`，测试计数全仓更新为 **15 套件 / 53 用例**，`CHANGELOG.md` 新增 `[1.0.2]` 小节，`README.md`、`docs/*` 与 `.github/*` 当前版本口径同步。推送提交 `205f068`、`778fd23` 与标签 `v1.0.2` 后，远端 CI run `52132110748` success（artifact `antigravity-cn-build-52132110748`，255589 B），Release run `52132136303` success（Release `v1.0.2` 资产：`antigravity-cn-v1.0.2-source.zip` 259460 B、`build-report.json` 2211 B）。
- 上一轮（2026-12-26 1.0.0 发布）完成摘要：`full` 模式真实应用隔离回归（Hub `/onboarding` `lang=zh-CN`、中文菜单树与 role/accelerator、加载遮罩、主进程辅助页与钩子包装）、修复 `Open {appName}` 模板误伤 `Open in Code Search`（`translator.js` v1.1.1 + 回归用例）、版本 `1.0.0`、标签 `v1.0.0` 与 GitHub Release 已发布；证据见 `docs/testing.md` §2.1～§2.3。
- 停点：`1.0.2` 已修复上一轮审查的三项高危运行时缺陷并补齐回归测试；CI 构建门禁、产物上传与标签自动发布已完善；剩余未验证的人工边界（已登录 profile 设置页/横幅、真实系统对话框、托盘点击/通知、SSH/远程/设备授权/计算机使用问答、WSL 菜单项、动态内容抽样、故障注入与网络抓包）已在 `docs/testing.md` §2.3/§2.4/§6 与 `docs/TASKS.md` T-M4-01 如实登记，不宣称全部手工验收通过。`.tmp/release-test/` 与 `.tmp/m4-perf/` 临时脚本与沙箱数据已清理；`.tmp/m3/` 为早期会话取证副本（保留未动）。

## 2. 下一步

按 `docs/TASKS.md` 未完成项推进：真实人工边界验收（T-M4-01 剩余项，需登录态/桌面交互或额外环境）与 T-M5-01 持续维护。另需用户确认：T-M2-01 词库人工终审责任与流程。开始前先实查 `git status`、`git log`、`VERSION`/`package.json` 并跑 `npm run check` 确认基线，同时查看 GitHub Actions 最近运行结果。

## 3. 已知坑与约束

- **验收基线**：`npm run check` 全绿（**15 套件 / 53 用例**，约 5～12 秒；`validate → check:version → test`）；`package.json` 的 `test` 脚本为 `node scripts/run-tests.mjs`（收集 `tests/*.test.mjs` 并以显式文件列表调用 `node --test`，兼容 Node 20：引号 glob 不会被展开，也规避 Node 24 不接受 `node --test tests` 目录参数）；CI 为 `.github/workflows/ci.yml`（`windows-latest` / Node 20）。
- **版本一致性门禁**：`scripts/check-version.mjs` 校验 `VERSION`/`package.json`、README 徽章 `version-<x>-` 与当前状态标题、`CHANGELOG.md` `## [<x>]`、`docs/install-deploy.md` 的 `"toolVersion"` 与 `查看工具版本（<x>）`、`docs/usage.md` `（当前 \`<x>\`）`、`docs/architecture.md` `"toolVersion"`；改版本或相关文档模板时须同步。
- **回滚用例注入点**：`patch/src/install.mjs` v1.2.1 支持 `deps.atomicWriteFile` / `deps.removeFileIfExists` 注入（仅测试用于验证写入失败回滚，不增加 CLI 绕过开关）；`tests/cli-rollback.test.mjs` 覆盖 T-PAT-08/09。
- **性能测量环境**：本机 CPU 持续约 100% 负载（外部工具占用），全新 profile 启动到引导页波动 8.5～27 秒；T-PERF-02 对照改用同一宿主机下持久隔离 profile 热启动（4 组中位数 原版 8,935 ms / 补丁 8,184 ms），计时脚本放 `.tmp/m4-perf/` 已清理。
- **真实基线实测（2.43.1）**：真实 `%LOCALAPPDATA%\Programs\antigravity\resources\app.asar` 大小 8,688,903，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`Antigravity.exe` `ecaae62e…c5bca2cf`；`language_server.exe` `4983d9bd…7b58152674`；`dist/main.js` 两处唯一锚点。
- **full 模式注入与钩子**：`dist/main.js` 早锚点后追加 `require("./agy-i18n-main.js").install()`，菜单锚点后追加 `applyMenu()`；新增 `dist/agy-i18n-main.js`、`-main-menu.js`、`-main-shell.js`；`patch/src/main-literals.mjs` 定点替换通知标题与托盘状态字面量（目标缺失/重复拒绝写入）。
- **单词字面量模板约束**：`translator.js` 对字面量仅单个英文单词的模板限制占位符值不得以小写单词开头（防止 `Open {appName}` 误吞 `Open in Code Search`）；静态扫描 `main.json` 74 条模板中该类模板仅 1 条（`tray.menu.openApp`），`renderer-extra.json` 无模板；新增此类模板或改匹配规则须同步 `tests/translator.test.mjs` 回归用例。
- **preload sandbox 约束**：Electron Hub 窗口默认 sandbox preload **不能 `require` 相对模块**；`dist/preload.js` 内联主世界脚本，修改后复跑 `tests/runtime-contract.test.mjs`。
- **沙箱隔离要求**：真实应用运行中 CLI 按进程名检测会拦截写入（退出码 11）；启动沙箱 `Antigravity.exe` **必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`**，否则语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`。
- **发布决策（2026-12-26 用户确认）**：MIT 许可；仅 GitHub 仓库/Release 分发（不发布 npm 公共包）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`；首个正式版本 `1.0.0` 已发布。
- **词库状态**：`locales/zh-CN/` 四份文件全部通过 `npm run validate`，条目为 `ai-reviewed`，待人工终审（T-M2-01，受阻）；词条 197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：会话级临时脚本/沙箱数据统一放 `.tmp/` 并清理；仓库根不得散落临时文件；`.tmp/m3/` 为早期会话取证副本（未动）；本轮 `.tmp/m4-perf/` 已清理。

## 4. 验收命令实测记录（2026-12-26 本轮）

```text
$ npm run check
（validate 通过：renderer-extra 197、main 270、glossary 30 术语 8 约定、whitelist 293 候选；check:version 后继运行）
ℹ tests 53
ℹ suites 15
ℹ pass 53
ℹ fail 0

$ node patch/cli.mjs --version
1.0.2

$ 回滚与配置键用例（tests/cli-rollback.test.mjs）
✔ 补丁后哈希校验失败时自动回滚到原版并清理备份/清单（T-PAT-08）
✔ 备份哈希不符时拒绝继续并回滚，不留下半补丁文件（T-PAT-08）
✔ 安装/卸载不修改 app_storage.json 用户配置键，清单记录 configKeysChanged 为空（T-PAT-09）

$ 沙箱启动耗时对照（T-PERF-02，.tmp/m4-perf）
全新 profile：原版稳定 11,550 ms / 补丁版 11,160 ms（差值 −390 ms）
持久 profile 热启动 4 组：原版 8,814 / 10,425 / 9,056 / 8,690 ms，补丁版 8,178 / 9,066 / 8,189 / 7,765 ms（中位数 8,935 vs 8,184 ms）
app.asar：8,688,903 → 8,811,522 字节（+122,619 字节，约 +1.41%）

$ 模板扫描（T-DOM-06，main.json）
占位符模板（字面量 ≥4）74 条；单词字面量模板 1 条（tray.menu.openApp: Open {appName}→打开 {appName}）

$ GitHub Actions CI（.github/workflows/ci.yml）
首轮 run 52076687249（ff9d05b）：failure，步骤 4 `npm run check` 在 Node 20 报 `Could not find '...tests\*.test.mjs'`
修复：scripts/run-tests.mjs + package.json test 脚本（提交 436c34f）→ run 52076913911：completed success（步骤 4/5 均 success）

$ npm run build:patch
补丁构建验证通过：v1.0.2（基线 antigravity-2.43.1-win32-x64）
  minimal: 1101 B → 92681 B｜检查 6 个 JS｜patchedSha256=acc2582712e45ba8d8acab64cdcd9e2cbee9d7e60ae75226ffac0c8173b11696
  full: 1101 B → 127704 B｜检查 9 个 JS｜patchedSha256=96e77d74c18f64589cf685bb6b94c89e193a6f814802b240d40bffd2740b2b7e
  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过
产物：dist/antigravity-cn-v1.0.2-source.zip（83 文件）
报告：dist/build-report.json
```
