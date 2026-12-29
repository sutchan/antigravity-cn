# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v4.0 |
| 日期 | 2026-12-28 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |

## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`1.0.6`**（`VERSION`/`package.json` 已同步，新增 Vercel 静态落地页 `landing/` 与 `vercel.json`）。M0～M4 核心完成（M2 词条仍为 `ai-reviewed`，人工终审 T-M2-01 待用户抽查确认）；版本历史与各版本修复见 `CHANGELOG.md`，测试证据见 `docs/testing.md`。
- 上一轮（2026-12-28，1.0.4 → 1.0.5）：在隔离沙箱（因 E 盘临时空间耗尽改置系统临时目录 `C:\Users\Admin\AppData\Local\Temp\agcn-safety`，结束后整目录删除）启动真实 2.43.1 应用完成三项实测并写入 `docs/testing.md` §2.7：① 故障注入（T-SAFE-01 通过：`v1-fault-all` 主世界与 main 注入抛错回退英文、无白屏；T-SAFE-04 变体 `v2-dict-empty`/`v3-fallback-en` 通过，真实 `zh-CN.json` 请求失败拦截因高负载下应用本地服务未就绪未取得有效证据，标「部分」；`v4-menu-fault.asar` 已生成未运行）；② 网络抓包与存储核对（T-SAFE-02 通过：请求主机仅回环 + `fonts.googleapis.com`/`fonts.gstatic.com`，WS 仅回环 `connect-websocket`，含 `enable-i18n` 帧 0，Cookie 空、无新增存储键，运行时静态审计无网络/存储 API）；③ 真实引导页运行时 DOM 动态抽样 19/19（T-DOM-05/06 引导页段）。同时用户确认三项决策（维持 CLI 不提供 GUI/包装脚本、不提供守护模式、词库抽查确认后统一改标 `reviewed`），并同步升级版本与文档。
- 停点：`npm run check` 全绿（24 套件 / 71 用例）与 `npm run build:patch`（v1.0.5）通过；1.0.5 改动尚未提交/推送。剩余人工边界（已登录 profile 设置页/横幅、真实系统对话框、托盘点击/通知、SSH/远程/设备授权/计算机使用问答、WSL 菜单项、聊天区 DOM、T-SAFE-04 低负载复验）保留在 `docs/TASKS.md` T-M4-01，不宣称全部手工验收通过。

## 2. 下一步

按 `docs/TASKS.md` 推进：用户抽查词库对照表后完成 T-M2-01 改标 `reviewed`（`npm run review:lexicon -- --out <文件>`）；剩余人工边界验收（T-M4-01，需登录态或桌面交互，可选低负载复验 T-SAFE-04 与运行 `v4-menu-fault` 变体）；T-M5-01 持续维护。开始前先实查 `git status`、`git log`、`VERSION`/`package.json` 并跑 `npm run check` 确认基线。

## 3. 已知坑与约束

- **验收基线**：`npm run check` = `validate → check:version → check:boundaries → test`（`scripts/run-tests.mjs` 以显式文件列表调用 `node --test`，兼容 Node 20/24）；CI 为 `.github/workflows/ci.yml`（`windows-latest` / Node 20）。
- **版本一致性门禁**：`scripts/check-version.mjs` 校验 `VERSION`/`package.json`、README 徽章与当前状态标题、`CHANGELOG.md` 版本小节、`docs/install-deploy.md` 的 `"toolVersion"` 与 `查看工具版本（<x>）`、`docs/usage.md` `（当前 \`<x>\`）`、`docs/architecture.md` `"toolVersion"` 及两项工作流关键步骤。
- **回滚用例注入点**：`patch/src/install.mjs` 支持注入 `deps.atomicWriteFile` / `deps.removeFileIfExists`（仅测试使用，不增加 CLI 绕过开关）；`tests/cli-rollback.test.mjs` 覆盖 T-PAT-08/09。
- **真实基线实测（2.43.1）**：真实 `app.asar` 8,688,903 B，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`Antigravity.exe` `ecaae62e…c5bca2cf`；`resources\bin\language_server.exe` `4983d9bd…7b58152674`；真实 `.gemini` mtime `2026-08-12T15:38:59.0727954Z`。
- **full 模式注入**：`dist/main.js` 两处唯一锚点注入 `install()` / `applyMenu()`；新增 `dist/agy-i18n-main.js`、`-main-menu.js`、`-main-shell.js`；`patch/src/main-literals.mjs` 定点替换通知标题与托盘状态字面量。本轮沙箱 `patched.asar` 为 8,815,518 字节、SHA-256 `02ff0676f97c83aeffb1c00f3bfedfb831929ced4ab37ca23307bbed5138c0cf`。
- **单词字面量模板约束**：`translator.js` 限制单词字面量模板的占位符值不得以小写单词开头（防止 `Open {appName}` 误吞 `Open in Code Search`）；新增此类模板须补 `tests/translator.test.mjs` 回归。
- **preload sandbox**：sandbox preload 不能 `require` 相对模块，主世界脚本以 JSON 字面量内联进 `dist/preload.js`；修改后复跑 `tests/runtime-contract.test.mjs`。
- **沙箱隔离**：真实应用运行中 CLI 按进程名检测会拦截写入（退出码 11）；启动沙箱 `Antigravity.exe` 必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`，否则语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`。仓库所在磁盘空间不足时（本轮 E 盘曾 0 字节可用），沙箱可临时改放系统临时目录独立目录并在当轮整目录删除（见 `docs/testing.md` §2.7、§4.1）。
- **沙箱 CDP 回归经验（1.0.5）**：CDP `send` 必须带超时并在连接关闭时 failAll，否则顶层 await 会挂起；`Fetch.enable` 拦截只应匹配目标 URL 模式（如 `*zh-CN.json*`），全量 `*` 会拖慢加载；宿主机 CPU 持续 100% 负载时无头隔离 profile 启动 30～105 秒且偶发退出码 `4294967295`，`zh-CN.json` 拦截场景下应用本地服务可能未就绪（只出现 Document 请求与 `Missing LS CSRF token cookie` 异常），此类结果不得计为通过。
- **发布决策**：MIT 许可；仅 GitHub 仓库/Release 分发（不发布 npm）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`；工具形态仅 CLI（不提供 GUI 与包装脚本）；不提供守护模式（更新后手动 `install`，已有 `repatch-after-update` 提示）；词库终审采用抽查确认后统一改标 `reviewed`。
- **词库状态**：`locales/zh-CN/` 四份文件通过 `npm run validate`，词条均为 `ai-reviewed`；197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：会话级临时脚本/沙箱数据统一放 `.tmp/` 并清理（空间不足时用系统临时目录独立目录并删除），仓库根不得散落临时文件。

## 4. 验收命令实测记录（2026-12-28，1.0.5）

```text
$ npm run check
validate 通过：renderer-extra 197、main 270、glossary 30 术语 8 约定、whitelist 293 候选
版本一致性检查通过：v1.0.5；边界静态审计通过（8/8 类别、13/13 注入符号）
tests 71 / suites 24 / pass 71 / fail 0

$ node patch/cli.mjs --version
1.0.5

$ npm run build:patch
补丁构建验证通过：v1.0.5（基线 antigravity-2.43.1-win32-x64）
  minimal: patchedSha256=acc2582712e45ba8d8acab64cdcd9e2cbee9d7e60ae75226ffac0c8173b11696
  full: patchedSha256=96e77d74c18f64589cf685bb6b94c89e193a6f814802b240d40bffd2740b2b7e
  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过
产物：dist/antigravity-cn-v1.0.5-source.zip（96 文件，279811 B）
```

1.0.5 尚未提交/推送（1.0.4 及更早的远端 CI/Release 核验见 `CHANGELOG.md` [1.0.4]）。
