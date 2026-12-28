# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v3.0 |
| 日期 | 2026-12-26 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |

## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`1.0.4`**（`VERSION`/`package.json` 已同步）。M0～M4 核心完成（M2 词条仍为 `ai-reviewed`，人工终审 T-M2-01 受阻）；版本历史与各版本修复见 `CHANGELOG.md`，测试证据见 `docs/testing.md`。
- 上一轮（2026-12-26，1.0.3 → 1.0.4）：完成中低危加固与审查项修复（asar 边界校验复用、原子写入加固、回滚容错、清单损坏降级、卸载哈希区分、日志脱敏、`--json` 错误输出）；新增词库人工终审工具 `npm run review:lexicon` 与 M4 边界静态审计 `npm run check:boundaries`（已纳入 `npm run check`）；随后精简全仓文档、清理冗余代码与 `.tmp/`、`dist/` 旧产物，并将版本升至 `1.0.4`。
- 停点：`npm run check` 全绿（24 套件 / 71 用例）与 `npm run build:patch` 通过；剩余人工边界（已登录 profile 设置页/横幅、真实系统对话框、托盘点击/通知、SSH/远程/设备授权/计算机使用问答、WSL 菜单项、动态内容抽样、故障注入与网络抓包）保留在 `docs/TASKS.md` T-M4-01，不宣称全部手工验收通过。

## 2. 下一步

按 `docs/TASKS.md` 推进：人工边界验收（T-M4-01，需登录态或桌面交互）、T-M2-01 词库人工终审（可用 `npm run review:lexicon` 生成对照表）、T-M5-01 持续维护。开始前先实查 `git status`、`git log`、`VERSION`/`package.json` 并跑 `npm run check` 确认基线。

## 3. 已知坑与约束

- **验收基线**：`npm run check` = `validate → check:version → check:boundaries → test`（`scripts/run-tests.mjs` 以显式文件列表调用 `node --test`，兼容 Node 20/24）；CI 为 `.github/workflows/ci.yml`（`windows-latest` / Node 20）。
- **版本一致性门禁**：`scripts/check-version.mjs` 校验 `VERSION`/`package.json`、README 徽章与当前状态标题、`CHANGELOG.md` 版本小节、`docs/install-deploy.md` 的 `"toolVersion"` 与 `查看工具版本（<x>）`、`docs/usage.md` `（当前 \`<x>\`）`、`docs/architecture.md` `"toolVersion"` 及两项工作流关键步骤。
- **回滚用例注入点**：`patch/src/install.mjs` 支持注入 `deps.atomicWriteFile` / `deps.removeFileIfExists`（仅测试使用，不增加 CLI 绕过开关）；`tests/cli-rollback.test.mjs` 覆盖 T-PAT-08/09。
- **真实基线实测（2.43.1）**：真实 `app.asar` 8,688,903 B，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`Antigravity.exe` `ecaae62e…c5bca2cf`；`language_server.exe` `4983d9bd…7b58152674`。
- **full 模式注入**：`dist/main.js` 两处唯一锚点注入 `install()` / `applyMenu()`；新增 `dist/agy-i18n-main.js`、`-main-menu.js`、`-main-shell.js`；`patch/src/main-literals.mjs` 定点替换通知标题与托盘状态字面量。
- **单词字面量模板约束**：`translator.js` 限制单词字面量模板的占位符值不得以小写单词开头（防止 `Open {appName}` 误吞 `Open in Code Search`）；新增此类模板须补 `tests/translator.test.mjs` 回归。
- **preload sandbox**：sandbox preload 不能 `require` 相对模块，主世界脚本以 JSON 字面量内联进 `dist/preload.js`；修改后复跑 `tests/runtime-contract.test.mjs`。
- **沙箱隔离**：真实应用运行中 CLI 按进程名检测会拦截写入（退出码 11）；启动沙箱 `Antigravity.exe` 必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`，否则语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`。
- **发布决策**：MIT 许可；仅 GitHub 仓库/Release 分发（不发布 npm）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`。
- **词库状态**：`locales/zh-CN/` 四份文件通过 `npm run validate`，词条均为 `ai-reviewed`；197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：会话级临时脚本/沙箱数据统一放 `.tmp/` 并清理，仓库根不得散落临时文件。

## 4. 验收命令实测记录（2026-12-26，1.0.4）

```text
$ npm run check
validate 通过：renderer-extra 197、main 270、glossary 30 术语 8 约定、whitelist 293 候选
版本一致性检查通过：v1.0.4；边界静态审计通过（8/8 类别、13/13 注入符号）
tests 71 / suites 24 / pass 71 / fail 0

$ node patch/cli.mjs --version
1.0.4

$ npm run build:patch
v1.0.4 构建验证通过（minimal / full），生命周期与源码打包通过
```

推送提交 `a4814ce`、标签 `v1.0.3`/`v1.0.4` 后远端核验：CI run `52296979498` success（artifact `antigravity-cn-build-52296979498`，266593 B），Release run `52296979840`（`v1.0.3`）与 `52296979558`（`v1.0.4`）均 success，Release 资产 `antigravity-cn-v1.0.3-source.zip`（280065 B）、`antigravity-cn-v1.0.4-source.zip`（271016 B）与各 `build-report.json`（2211 B）。
