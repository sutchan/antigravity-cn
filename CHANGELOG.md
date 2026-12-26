# 版本变更记录（CHANGELOG）

本文件记录 antigravity-cn 项目的所有重要变更。格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循语义化版本（SemVer）。

> 说明：项目当前处于 `0.x` 开发阶段，`0.1.0` 为文档基线版本，不包含可安装的补丁工具；首个可安装版本将在 M3 完成后编号。变更类型：`Added`（新增）、`Changed`（变更）、`Deprecated`（弃用）、`Removed`（移除）、`Fixed`（修复）、`Security`（安全）。

## [Unreleased]

### Added

- 新增接力执行文档体系：`PROMPT.md`（项目接力执行指令与分阶段验收命令）、`docs/TASKS.md`（唯一任务清单，登记 M3/M4/M5 剩余工作与受阻项）、`docs/STATE.md`（交接状态、已知坑与验收命令实测记录），并同步 `docs/README.md` 索引至 v1.1。
- 新增完整项目文档体系：
  - `README.md`（项目说明）
  - `docs/README.md`（文档索引与维护约定）
  - `docs/architecture.md`（架构设计说明）
  - `docs/install-deploy.md`（安装与部署指南）
  - `docs/usage.md`（使用说明）
  - `docs/development.md`（开发规范）
  - `docs/testing.md`（测试说明）
  - `docs/faq.md`（常见问题说明）
  - `docs/glossary.md`（术语表）
  - `CHANGELOG.md`（本文件）
- 新增 M1 可行性验证报告 `docs/m1-feasibility.md`：记录官方 zh-CN 启用路径、主进程中文菜单重建、更新重打流程、注入层词库增强的 PoC 实测结论与最终技术选型。
- 补充 `docs/application-analysis.md`：新增 §1.3.1（`language_server.exe` 内嵌资源为非标准拼接压缩包、标准解包替换不可靠的实证）；§2.3 补门控自举死结代码级证据（`experiments` 仅来自 Mendel 帧、本地覆盖不注入、devMode 无法本地自举、本机进程与存储复核结果）。
- 同步 `docs/architecture.md` §3.1：不改 `language_server.exe` 的原因补充内嵌压缩包解包重写不可靠这一技术性硬依据。
- M2 词库成果：`locales/zh-CN/` 补充词库（`renderer-extra.json` 197 条、`main.json` 270 条、`glossary.json` 30 术语、`whitelist.json` 293 候选分类），以及 `scripts/validate-locales.mjs` 静态校验脚本（词条均为 `ai-reviewed`，待人工终审）；详见 `docs/m2-dictionary.md`。
- M3 补丁器基础模块：`patch/src/`（asar 读写、原子写入、基线/清单、SHA-256、日志、路径、进程检测与统一错误码）与 `patch/runtime/`（主进程翻译核心、渲染层注入脚本与注入模板）；同时添加 `VERSION`、`package.json`（1.0.0）。
- M3 补丁器 CLI 与编排：`patch/cli.mjs`（install/uninstall/status/diagnose、--install-dir/--data-dir/--baseline/--mode/--json）与 `patch/src/` 编排模块（inject-build、install、uninstall、inspect）；按 `minimal` 模式内联展开两段渲染层子脚本与词库生成单段 `RENDERER_SCRIPT`，备份/还原 SHA-256 校验、失败回滚、不兼容版本零写入拒绝。
- 真实 2.43.1 适配基线 `manifests/baseline-2.43.1.json`：由本机原版 `app.asar` 只读实测（大小 8,688,903，SHA-256 `8f9bc53c…e7703d2`，锚点 `setupApplicationMenu)(url);` 唯一出现，preload 含 `webFrame`）；只读 `diagnose` 已验证检测版本、哈希与锚点一致。
- `tests/` 自动化测试：`locale-validation.test.mjs`（词库校验 CLI 与校验函数）、`translator.test.mjs`（翻译核心与 HTML/data URL）、`runtime-contract.test.mjs`（注入构建标记、占位字面量与展开后语法断言）、`cli-lifecycle.test.mjs`（`.tmp/` 沙箱生命周期集成：安装、幂等、状态/诊断、还原、cleanup-only、不兼容拒绝）、`runtime-injection.test.mjs`（合成 DOM/WebSocket 沙箱验证 `enable-i18n` 注入、DOM 翻译/跳过规则与日志脱敏）；`npm run check` 全绿（7 套件 / 26 用例）。

### Fixed

- `patch/src/inject-build.mjs` 的构建标记替换原先只替换注释标记、残留占位字面量（`{}`/`true`/`[]`/`""`），导致生成的 `RENDERER_SCRIPT` 与 core 脚本语法错误；改为连同占位字面量成对替换，并在 `tests/runtime-contract.test.mjs` 增加展开后 `vm.Script` 语法断言防止回归。

### Changed

- `docs/requirements.md`：补充 M1 已实测结论（§6.4），同步状态表、关联文档与里程碑 M1 完成标记。
- `README.md`：校准当前状态表、交付形态与仓库结构，如实反映 M2 完成、M3 CLI/编排/测试与真实 2.43.1 基线已落地、`minimal` 模式可用而 `full` 模式与真实应用验收待完成，并同步接力执行文档导航。
- 源码拆分（≤200 行规范）：`scripts/validate-locales.mjs` 拆为 `locale-utils.mjs`、`locale-checks.mjs`、`whitelist-checks.mjs` 与入口；`patch/runtime/renderer.js` 拆为入口模板与 `renderer-flags.js`、`renderer-dom.js` 两段子脚本，由 patcher 内联拼接为单段 `RENDERER_SCRIPT` 注入。校验输出与 214 行注入逻辑经实证保持一致。
- `package.json` 的 `test` 脚本改为 `node --test "tests/*.test.mjs"`（本机 Node 24 不接受 `node --test tests` 目录参数）；`PROMPT.md` 验收口径相应升级为全量 `npm run check`。

## [0.1.0] - 2026-12-26

### Added

- 初始化仓库：添加 `.gitignore`（忽略 `.tmp/`）与 VS Code 工作区配置 `antigravity-cn.code-workspace`。
- 新增应用分析报告 `docs/application-analysis.md`：基于 Antigravity `2.43.1` / Electron `44.9.1` 的安装结构、i18n 机制（7,577 条官方 zh-CN 词条、`enable-i18n` 门控）与未汉化缺口分析。
- 新增需求基线 `docs/requirements.md`：确定交付形态、汉化范围、平台版本与词库策略四项决策，定义 FR-01～FR-12、非功能需求、验收标准、里程碑（M0～M5）与风险缓解。
