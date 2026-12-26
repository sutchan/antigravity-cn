# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v1.6 |
| 日期 | 2026-12-26 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |

## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`0.9.0` 预发布**（`VERSION`/`package.json`，未发布、未 commit/tag）。M0/M1/M2 已完成（M2 词条待人工终审）；M3 `minimal` 模式已落地；M4 `minimal` 真实应用 CDP 沙箱回归完成，发布材料与文档定稿完成；`full` 模式（主进程壳层）尚未实现。
- HEAD：`03b4117 fix(patch): 修复构建标记替换残留占位字面量`（外部会话于 2026-12-26 22:00:46 提交，已包含本轮 preload 内联修复、`tests/runtime-contract.test.mjs` 回归断言、`tests/runtime-injection.test.mjs`、`manifests/baseline-2.43.1.json` 及部分接力文档）；当前工作区未提交改动（未经明确要求不 commit/push）：
  - 修改：`CHANGELOG.md`、`PROMPT.md`、`README.md`、`VERSION`、`package.json`、`docs/README.md`、`docs/STATE.md`、`docs/TASKS.md`、`docs/architecture.md`、`docs/faq.md`、`docs/install-deploy.md`、`docs/requirements.md`、`docs/testing.md`、`docs/usage.md`；
  - 新增：`LICENSE`。
  注：外部提交之后若继续编辑，先 `git log`/`git status` 实查，避免按旧快照判断。
- 本轮完成：
  1. **T-M4-01（minimal 部分）真实应用 CDP 沙箱回归**：沙箱副本安装/幂等/卸载还原、进程占用退出码 11 零写入、真实页面 `lang=zh-CN`、`chrome.i18n.getMessage=语言`、引导页中文、DOM 翻译/属性/空白/跳过规则全部通过、未捕获异常 0；两次隔离新 profile 从启动到稳定中文 12,250 ms / 8,548 ms；真实安装目录哈希前后一致；记录见 `docs/testing.md` §2.1。
  2. **真实回归发现并修复 preload 缺陷**：sandbox preload 不支持 `require("./agy-i18n-core.js")` 导致注入静默失败；改为在 `preload.js` 末尾装载片段内联 `rendererScript` JSON 字面量（`patch/src/inject-build.mjs` v1.0.2），并在 `tests/runtime-contract.test.mjs` 增加回归断言（测试 27 用例）。
  3. **T-M4-02 发布材料与文档定稿（已完成移出 TASKS）**：用户拍板 MIT 许可、仅 GitHub 仓库/Release 分发（不发布 npm）、仅支持 Windows 10/11 x64 + Antigravity 2.43.1、版本改为 `0.9.0` 预发布（`full` 模式与人工验收后再升 `1.0.0`）；新增 `LICENSE`，回填 `docs/usage.md`、`docs/install-deploy.md`、`docs/faq.md`、`docs/requirements.md` §0/§10、`docs/architecture.md`、`README.md`、`CHANGELOG.md` 等。
- 停点：`full` 模式未实现；T-M4-01 剩余交互/`full` 模式相关验收未做；T-M2-01 人工终审受阻；沙箱首次运行在真实 `.gemini` 留下的 `daemon\hub_41520.json` 已按用户确认删除（只删该文件，其他同期文件未动）；本轮改动按用户确认做本地 commit（不 push）。

## 2. 下一步

按 `docs/TASKS.md` 第一条未阻塞任务推进：**T-M3-05 `full` 模式主进程壳层实现**（主进程菜单/对话框/托盘/辅助页面 + `main.json` 词条 + 单测与沙箱回归），随后完成 T-M4-01 剩余交互/性能/安全验收与 T-M5-01 持续维护。开始前先实查 `git status`、`git log` 与版本号（注意其他会话可能已提交/改版），再跑 `npm run check` 确认基线。另需用户确认：T-M2-01 审校责任人、T-M3-05 排期。

## 3. 已知坑与约束

- **验收基线**：`npm run check` 全绿（7 套件 / 27 用例，约 3–6 秒）；`package.json` 的 `test` 脚本为 `node --test "tests/*.test.mjs"`，本机 Node 24 不接受 `node --test tests` 目录参数。
- **真实基线实测（2.43.1）**：本机 `%LOCALAPPDATA%\Programs\antigravity\resources\app.asar` 大小 8,688,903，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`Antigravity.exe` SHA-256 `ECAAE62E174D282770CD3227815A492172C44033B6E68204BCAC8E28C5BCA2CF`；`resources\bin\language_server.exe` SHA-256 `4983D9BDA866057AD119E6635F268EEB1F0A6FA26D7155A703D3CA7B58152674`；`dist/main.js` 锚点为压缩后的 `(0, menu_1.setupApplicationMenu)(url);`；`dist/preload.js` 含 `webFrame`。只读 `diagnose` 已验证版本/哈希/锚点/状态。
- **preload sandbox 约束（本轮修复）**：Electron Hub 窗口默认 sandbox preload，**不能 `require` 相对模块**；`dist/preload.js` 装载片段必须自包含（当前把 `buildRendererScript` 结果以 `JSON.stringify` 字面量内联，通过 `require("electron").webFrame.executeJavaScript(script)` 注入主世界）。`dist/agy-i18n-core.js`、`dist/agy-i18n-translator.js` 仍写入 asar（供后续 `full` 模式/共享词库使用），但 minimal 的 preload 不依赖它们。修改注入模板后务必复跑 `tests/runtime-contract.test.mjs`（含 preload 内联断言）。
- **构建标记替换陷阱（已修）**：`inject-build.mjs` 必须连同占位默认字面量成对替换（`/*__AGCN_RENDERER_DICT__*/{}`、`/*__AGCN_ENABLE_DOM__*/true`、`/*__AGCN_MAIN_DICT__*/[]`、`/*__AGCN_RENDERER_DICT__*/[]`、`/*__AGCN_RENDERER_SCRIPT__*/""`），否则残留占位符导致语法错误；已有 `vm.Script` 语法断言防回归。
- **沙箱隔离要求（M4 踩坑）**：真实 Antigravity 正在运行时，CLI 按进程名检测会拦截写入（退出码 11，预期行为）；沙箱自动化测试通过 `main(argv, deps)` 注入空进程检测，**不增加 CLI 绕过开关**，`--install-dir` 必须指向 `.tmp/` 副本。启动沙箱 `Antigravity.exe` 时**必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`**：仅隔离 `APPDATA`/`LOCALAPPDATA`/`--user-data-dir` 不够，应用语言服务器会以 `--app_data_dir antigravity` 读写真实 `%USERPROFILE%\.gemini\antigravity`（首次 M4 沙箱尝试在真实 `.gemini` 产生/修改了 `daemon\hub_41520.json`、`conversation_summaries.db` 等文件；已按用户确认删除 `hub_41520.json`（明确沙箱端口文件），其他同期文件未动，后续运行已完全隔离）。完全隔离的新 profile 无登录态，界面停在 `/onboarding` 引导页（中文），无法验证设置页/已登录交互。
- **环境限制**：沙箱应用探测 WSL 时调用 `wsl.exe` 被本机安全策略阻止（日志 `spawn EPERM`），属环境限制，与补丁无关；`taskkill /PID <沙箱主进程> /T /F` 只结束沙箱进程树，不影响真实 4 个 Antigravity 进程。
- **`minimal` 与 `full` 范围**：当前仅 `minimal` 可用：改写 `dist/preload.js` + 新增 `agy-i18n-core.js`/`agy-i18n-translator.js`，不改 `dist/main.js`、`app_storage.json`、`language_server.exe`、`Antigravity.exe`；主进程菜单/对话框/托盘/辅助页面仍为英文，属 `full` 模式（T-M3-05）范围。`--mode full` 当前返回用法错误。
- **发布决策（2026-12-26 用户确认）**：MIT 许可（`LICENSE`，不含官方词条与官方程序文件）；仅 GitHub 仓库/Release 分发（不发布 npm 公共包）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`（其他版本 `incompatible` 零写入拒绝）；版本 `0.9.0` 预发布，不 commit/tag，`full` 模式与人工验收后再升 `1.0.0`。记录固定到 `docs/requirements.md` §0/§10、`docs/install-deploy.md` §7、`README.md`。
- **词库状态**：`locales/zh-CN/` 四份文件全部通过 `npm run validate`，但条目为 `ai-reviewed`，待人工终审（T-M2-01，受阻）；词条 197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：本轮 `.tmp/m4*` 沙箱（约 655 MB 副本 + profile + 脚本 + 截图）已全部清理；`.tmp/m3/inspect.mjs`、`.tmp/m3/unpack.mjs` 与 `.tmp/m3/app-src/` 为早期会话取证脚本/解包副本，保留未动；可安全删除但清理前确认无并行会话使用。
- **文档同步**：`docs/testing.md` §2.1 保存本轮 CDP 回归完整证据；`docs/TASKS.md` 已移除完成的 T-M4-02、新增 T-M3-05；`docs/requirements.md` §10 第 5 项已回填；`CHANGELOG.md` 已登记修复与文档变更。本轮改动已按用户确认做本地 commit（不 push）。

## 4. 验收命令实测记录（2026-12-26）

```text
$ npm run check
> npm run validate && npm test
本地化词库校验通过。
  renderer-extra: 197 条（含扫描外补充 2 条）
  main: 270 条
  glossary: 30 个术语，8 条约定
  whitelist: officialCovered 44、keepEnglish 14、excluded 40，候选总数 293
ℹ tests 27
ℹ suites 7
ℹ pass 27
ℹ fail 0
Exit Code: 0

$ node patch/cli.mjs --version
0.9.0

$ node --check <patch/cli.mjs patch/src/*.mjs scripts/*.mjs>
全部通过（无输出）

$ 真实应用 CDP 沙箱回归（.tmp 沙箱，隔离 profile；详见 docs/testing.md §2.1）
install(harness 空进程检测): status=patched appVersion=2.43.1 ms=926
重复 install: status=already-patched
真实运行中 CLI install（沙箱目标）: exit=11，沙箱 asar 哈希未变
CDP: stableAtMs=12250 / 8548；lang=zh-CN；chrome.i18n.getMessage=语言
     wsHook=true；domHook=true；exceptions=0；全部断言 true
DOM 探针: Archive Workspace→归档工作区；System Settings→系统设置；
          Open in Code Search→在代码搜索中打开；跳过标记保持英文；空白保留
uninstall: status=restored；沙箱 asar SHA-256=8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2
真实目录哈希（前后一致）: app.asar 8f9bc53c…7703d2；Antigravity.exe ECAAE62E…C5BCA2CF；language_server.exe 4983D9BD…58152674
```
