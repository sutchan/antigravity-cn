# Antigravity 简体中文汉化（antigravity-cn）

[![Version](https://img.shields.io/badge/version-1.0.3-brightgreen.svg)](VERSION)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-blue.svg)](docs/install-deploy.md)
[![Antigravity](https://img.shields.io/badge/Antigravity-2.43.1-blueviolet.svg)](manifests/baseline-2.43.1.json)
[![Tests](https://img.shields.io/badge/tests-24%20suites%20%2F%2071%20cases-brightgreen.svg)](docs/testing.md)
[![Node](https://img.shields.io/badge/Node.js-%E2%89%A520-339933.svg)](package.json)

面向 Windows 版 **Google Antigravity Hub**（Electron 桌面应用）的简体中文汉化项目：通过**可逆的本地补丁工具**与**增量补充词库**，启用应用内置的官方 `zh-CN` 语言包，并补齐 Electron 主进程壳与渲染层硬编码英文的汉化缺口。

> **非官方声明**：本项目为个人/社区本地化工具，**与 Google 无任何关联**，未获 Google 认可或授权；不提供账号破解、去限制或任何绕过授权的功能。应用内置官方词条的再分发须遵守 Google 相关条款，本项目在运行时读取用户本机已有的官方词条。详见 [`docs/requirements.md`](docs/requirements.md) 与 [`docs/faq.md`](docs/faq.md)。

## 核心特性

- **两种安装模式**：`minimal`（官方中文启用 + 渲染层缺口 DOM 翻译）与 `full`（在前者基础上增加主进程菜单/对话框/托盘/辅助页面汉化）。
- **官方词条优先**：复用应用内置 7,577 条官方 `zh-CN` 词条，仅对未汉化缺口做增量自译与术语统一。
- **安全可逆**：只改写 `resources\app.asar`；写入前校验版本/哈希/锚点，自动备份并 SHA-256 校验，原子写入失败回滚，卸载逐字节还原。
- **更新兼容**：识别应用自动更新后的新版原版文件并支持重打（`repatch-after-update`）；不兼容版本零写入拒绝。
- **零远程加载**：词库与注入脚本随本地构建内联，不联网拉取词条、不触碰账号/Cookie/Token 与会话数据。
- **失败降级**：所有注入与钩子异常均静默回退英文界面，不导致白屏或启动失败。

## 两种模式对比

| 能力 | `minimal` | `full` |
| --- | :---: | :---: |
| 启用官方 `zh-CN` 语言包（`enable-i18n` 注入，不开启开发者模式） | ✅ | ✅ |
| 渲染层缺口 DOM 翻译（`renderer-extra.json` 197 条） | ✅ | ✅ |
| 主进程菜单 / 托盘 / 对话框 / 辅助页面翻译（`main.json` 270 条） | — | ✅ |
| 主进程通知标题 / 托盘状态字面量替换 | — | ✅ |
| 改写 `dist/preload.js` + 新增 `agy-i18n-core.js` / `agy-i18n-translator.js` | ✅ | ✅ |
| 改写 `dist/main.js`（两处锚点）+ 新增 `agy-i18n-main*.js` + 定点字面量替换 | — | ✅ |
| 不改 `app_storage.json`、`language_server.exe`、`Antigravity.exe`、用户数据 | ✅ | ✅ |

> 详细模式行为与已验证范围见 [`docs/install-deploy.md`](docs/install-deploy.md) 与 [`docs/testing.md`](docs/testing.md)。

## 快速开始（源码运行，需 Node.js ≥20）

**前置条件**：Windows 10/11 x64；已安装 Antigravity `2.43.1`（其他版本会被零写入拒绝）；Node.js ≥20；安装/卸载前**完全退出 Antigravity**（运行中会被拒绝，退出码 `11`）。

```bash
node patch/cli.mjs --help          # 查看命令与选项
node patch/cli.mjs diagnose        # 只读诊断：环境、路径、基线、锚点与运行中进程
node patch/cli.mjs install         # 安装（默认 minimal 模式；加 --mode full 启用主进程壳层汉化）
node patch/cli.mjs status          # 查看安装状态与备份完整性
node patch/cli.mjs uninstall       # 校验备份并逐字节还原
npm run check                      # 词库校验 + 版本一致性 + 边界静态审计 + 全部自动化测试（24 套件 / 71 用例）
npm run build:patch                # 合成夹具构建验证（minimal/full）+ 源码分发包与构建报告
npm run review:lexicon             # 词库人工终审对照表（支持 --kind/--module/--status/--sample/--seed/--format/--out）
npm run check:boundaries           # M4 边界静态审计（词库覆盖与注入符号，仅静态检查）
```

- 自定义安装/数据目录：`--install-dir <路径>`、`--data-dir <路径>`（默认数据目录 `%LOCALAPPDATA%\antigravity-cn\`）。
- 机器可读输出：普通命令加 `--json`；退出码 `0/1/2/10/11/12/13/14` 含义见 [`docs/install-deploy.md`](docs/install-deploy.md)。
- 完整步骤、注意事项与卸载/重打流程见 [`docs/install-deploy.md`](docs/install-deploy.md) 与 [`docs/usage.md`](docs/usage.md)。

## 当前状态（`1.0.3` 正式版）

| 阶段 | 内容 | 状态 |
| --- | --- | --- |
| M0 需求基线 | 应用分析、需求定稿 | 已完成 |
| M1 可行性验证（PoC） | 官方 zh-CN 启用路径、主进程中文菜单、更新重打流程、注入层词库增强 | 已完成（[`docs/m1-feasibility.md`](docs/m1-feasibility.md)） |
| M2 词库建设 | 官方词条核对、缺口清单、主进程/模板词条提取、补充词库与术语定稿 | 已完成（[`docs/m2-dictionary.md`](docs/m2-dictionary.md)，词条 `ai-reviewed` 待人工终审） |
| M3 补丁器实现 | 检测/备份/安装/还原/状态/重打/诊断与 CLI；`minimal` 与 `full` 两种模式 | 已完成（合成测试 + 真实 asar 副本沙箱验证） |
| M4 回归与发布 | 全量验收回归、使用说明与免责声明定稿 | 已完成核心回归并发布 `1.0.0`（2026-12-26）：`minimal` 真实应用 CDP 沙箱回归（§2.1）、`full` 真实 asar 副本沙箱验证（§2.2）与真实应用隔离回归（§2.3）；尚未执行的手工边界见 `docs/testing.md` §2.3 与 §6 |
| M5 持续维护 | 跟随 Antigravity 新版本适配 | 规划中 |

- 基线版本：Windows 版 Antigravity `2.43.1`（Electron `44.9.1`）；支持政策仅 Windows 10/11 x64 + `2.43.1`。
- 项目版本：`1.0.3` 正式版（2026-12-26；`1.0.2` 高危运行时修复、`1.0.1` 构建/发布工作流与 `1.0.0` 首个正式发布见 [GitHub Releases](https://github.com/sutchan/antigravity-cn/releases)）。
- 门禁：`npm run check` 全绿（24 套件 / 71 用例，含 `npm run check:version` 版本一致性检查与 `npm run check:boundaries` 边界静态审计）与 `npm run build:patch`（合成夹具构建验证 + 源码打包）；GitHub Actions CI（`.github/workflows/ci.yml`）在 push/PR 时于 `windows-latest` / Node 20 运行门禁、补丁构建验证并上传构建产物与报告；推送 `v*` 标签时 `.github/workflows/release.yml` 自动校验版本并发布 Release 资产（源码 zip 与构建报告，不含 Antigravity 官方文件）。
- 已验证证据：`minimal` 真实应用 CDP 沙箱回归（[`docs/testing.md`](docs/testing.md) §2.1）、`full` 真实 asar 副本沙箱生命周期（§2.2）、真实应用隔离回归（§2.3）与剩余可执行边界（§2.4：回滚用例 T-PAT-08/09、原版/补丁启动耗时对照 T-PERF-02、单词字面量模板静态扫描 T-DOM-06）；§2.5 高危运行时修复与 §2.6 中低危加固及辅助工具；已登录设置页交互、系统对话框/托盘点击、故障注入与网络抓包等未验证边界已如实记录，相关手工验收继续列入 T-M4-01。

## 安全与退出码

- **唯一补丁面**：`resources\app.asar`；**不改** `language_server.exe`、`Antigravity.exe`、`app_storage.json` 及用户会话/项目数据。
- **备份还原**：备份 `backup\app.asar`、清单 `manifest.json` 与日志位于独立数据目录；卸载前校验当前哈希与备份 SHA-256，确保可逐字节还原；更新后若文件已被替换，卸载仅清理过期清单与备份，不用旧备份覆盖新版文件。
- **进程占用**：检测到 Antigravity 相关进程运行时中止写入（退出码 `11`），不强杀进程。
- **失败降级**：注入或钩子异常时静默回退英文界面，应用正常启动。

| 退出码 | 含义 |
| --- | --- |
| `0` | 成功 |
| `1` | 用法错误 / 模式切换需先卸载 |
| `2` | 内部错误 |
| `10` | 版本或锚点不兼容（零写入拒绝） |
| `11` | Antigravity 进程正在运行（中止写入） |
| `12` | 文件校验失败 |
| `13` | 文件读写失败 |
| `14` | 尚未安装补丁 |

## 常见问题

- **为什么界面偶尔先英文再变中文？** 官方 i18n 启用存在等待超时，首屏可能短暂显示英文，随后自动切换中文；详见 [`docs/faq.md`](docs/faq.md)。
- **Antigravity 更新后怎么办？** 退出应用后重新运行 `node patch/cli.mjs install`，工具会识别新版原版文件并重打；未适配版本会以退出码 `10` 零写入拒绝。
- **如何还原？** 运行 `node patch/cli.mjs uninstall`，按备份逐字节还原 `app.asar` 并清理工具数据。
- **需要联网吗？** 不需要；工具不加载远程词库或脚本，也不收集/上传任何数据。
- **为什么不发布 npm 包？** 项目仅通过 GitHub 仓库/Release 分发（不含 Antigravity 官方文件与官方词条）。

更多问答见 [`docs/faq.md`](docs/faq.md)。

## 文档导航

完整索引见 [`docs/README.md`](docs/README.md)。

| 文档 | 说明 |
| --- | --- |
| [`docs/install-deploy.md`](docs/install-deploy.md) | 安装与部署指南：CLI 选项、安装/还原/重打流程、数据目录、沙箱与发布流程 |
| [`docs/usage.md`](docs/usage.md) | 使用说明：日常操作、语言切换、更新后处理、词库维护与诊断 |
| [`docs/faq.md`](docs/faq.md) | 常见问题：安装、语言切换、首屏闪烁、更新兼容、杀软与合规 |
| [`docs/architecture.md`](docs/architecture.md) | 架构设计：补丁面与注入点、运行时链路、生命周期状态机、降级与安全设计 |
| [`docs/testing.md`](docs/testing.md) | 测试说明：分层、沙箱方法、用例清单、当前测试状态与验收指标 |
| [`docs/development.md`](docs/development.md) | 开发规范：编码约定、提交与版本、文档规范、安全红线 |
| [`docs/requirements.md`](docs/requirements.md) | 需求基线：范围、FR-01～FR-12、验收标准与里程碑 |
| [`docs/m1-feasibility.md`](docs/m1-feasibility.md) / [`docs/m2-dictionary.md`](docs/m2-dictionary.md) | M1 PoC 实测报告 / M2 词库治理报告 |
| [`docs/glossary.md`](docs/glossary.md) | 术语表：统一译名、状态名、关键路径与配置键 |
| [`docs/TASKS.md`](docs/TASKS.md) / [`docs/STATE.md`](docs/STATE.md) / [`PROMPT.md`](PROMPT.md) | 任务清单 / 交接状态 / 接力执行指令（项目内部协作） |
| [`CHANGELOG.md`](CHANGELOG.md) | 版本变更记录 |

## 仓库结构

```text
antigravity-cn/
├─ README.md                     # 项目说明（本文件）
├─ LICENSE                       # MIT 许可（不含官方词条与 Antigravity 程序文件）
├─ VERSION / package.json        # 版本号（1.0.3）与 npm 脚本
├─ PROMPT.md / CHANGELOG.md      # 接力执行指令与版本变更记录
├─ patch/cli.mjs                 # 命令行入口（install/uninstall/status/diagnose）
├─ patch/src/                    # 补丁核心与命令编排（asar、原子写入、备份、注入构建、编排、诊断等）
├─ patch/runtime/                # 运行时注入与主进程壳层脚本、翻译核心
├─ locales/zh-CN/                # 补充词库、术语表与白名单（renderer-extra/main/glossary/whitelist）
├─ manifests/                    # 应用版本适配基线（baseline-2.43.1.json：哈希、大小、锚点）
├─ scripts/                      # 词库校验、测试入口、版本一致性、边界审计、词库审校、补丁构建与源码打包脚本
├─ tests/                        # 自动化测试（24 套件 / 71 用例）与合成 asar 夹具
├─ docs/                         # 项目文档（索引见 docs/README.md）
├─ dist/                         # 构建产物（源码分发 zip 与 build-report.json，已 gitignore）
├─ .github/                      # CI（workflows/ci.yml）、标签发布（workflows/release.yml）、社区健康文件与 Issue / PR 模板
└─ .tmp/                         # 本地临时目录（已 gitignore，不入库）
```

## 参与与反馈

- 反馈问题请使用仓库的 [Issue 模板](.github/ISSUE_TEMPLATE/bug_report.yml)，功能建议可使用 [功能建议模板](.github/ISSUE_TEMPLATE/feature_request.yml)，附上 Antigravity 版本、补丁模式、复现步骤与脱敏后的诊断输出（`node patch/cli.mjs diagnose --json`）。**请勿附带账号、Cookie、Token 等敏感数据。**
- 更多排查与帮助入口见 [`.github/SUPPORT.md`](.github/SUPPORT.md)；安全漏洞请勿公开提交，按 [`.github/SECURITY.md`](.github/SECURITY.md) 报告。
- 提交代码前请阅读 [`docs/development.md`](docs/development.md)、[`.github/CONTRIBUTING.md`](.github/CONTRIBUTING.md) 与 [`docs/testing.md`](docs/testing.md)，遵守 [`.github/CODE_OF_CONDUCT.md`](.github/CODE_OF_CONDUCT.md)，并确认 `npm run check` 通过；PR 模板见 [`.github/pull_request_template.md`](.github/pull_request_template.md)，治理说明见 [`.github/GOVERNANCE.md`](.github/GOVERNANCE.md)。
- 所有会改写文件的验证请在 `.tmp/` 沙箱副本与隔离数据目录中进行，**不得触碰真实安装目录与用户数据**；临时文件统一放在 `.tmp/` 并在结束前清理。

## 许可与免责声明

- 本项目代码与自译补充词库采用 [MIT 许可](LICENSE)。
- **不包含** Antigravity 官方程序文件与官方 `zh-CN` 词条；其权利归 Google 所有，不适用本项目许可，使用时须遵守 Google 相关条款。
- 本项目为非官方个人/社区工具，与 Google 无任何关联，不提供账号破解、去限制或绕过授权功能。
- 分发仅通过 GitHub 仓库/Release（不含任何 Antigravity 官方文件），不发布 npm 公共包。
