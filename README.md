# Antigravity 简体中文汉化（antigravity-cn）

面向 Windows 版 **Google Antigravity Hub**（Electron 桌面应用）的简体中文汉化项目：通过可逆的本地补丁工具与增量补充词库，启用应用内置的官方 zh-CN 语言包，并补齐 Electron 主进程壳与渲染层硬编码英文的汉化缺口。

> **非官方声明**：本项目为个人/社区本地化工具，与 Google 无任何关联，未获 Google 认可或授权；不提供账号破解、去限制或任何绕过授权的功能。应用内置官方词条的再分发须遵守 Google 相关条款，本项目在运行时读取用户本机已有的官方词条，详见 [docs/requirements.md](docs/requirements.md) 与 [docs/faq.md](docs/faq.md)。

## 当前状态

| 阶段 | 内容 | 状态 |
| --- | --- | --- |
| M0 需求基线 | 应用分析、需求定稿 | 已完成 |
| M1 可行性验证（PoC） | 官方 zh-CN 启用路径、主进程中文菜单、更新重打流程、注入层词库增强 | 已完成（见 [docs/m1-feasibility.md](docs/m1-feasibility.md)） |
| M2 词库建设 | 官方词条核对、渲染层缺口清单、主进程/模板词条提取、补充词库与术语定稿 | 已完成（见 [docs/m2-dictionary.md](docs/m2-dictionary.md)，词条 `ai-reviewed` 待人工终审） |
| M3 补丁器实现 | 检测/备份/安装/还原/状态/重打/诊断与 CLI | 已完成：`minimal` 与 `full` 两种模式均已落地（`patch/cli.mjs`、核心编排、运行时注入、真实 2.43.1 基线清单、13 套件 / 44 用例测试；`full` 模式经合成测试与真实 asar 副本沙箱验证，真实应用界面验收待 T-M4-01） |
| M4 回归与发布 | 全量验收回归、使用说明与免责声明定稿 | 进行中：`minimal` 模式已完成真实应用 CDP 沙箱回归（见 [docs/testing.md](docs/testing.md) §2.1）；`full` 模式已完成合成测试与真实 asar 副本沙箱验证（§2.2）；使用说明、安装部署、FAQ、许可（MIT）、分发（GitHub）与支持政策（仅 Windows x64 + 2.43.1）已定稿；剩余真实应用交互与 `full` 界面验收（T-M4-01） |
| M5 持续维护 | 跟随 Antigravity 新版本适配 | 规划中 |

**当前已具备基于真实 2.43.1 基线的 `minimal` 与 `full` 两种模式补丁能力**（CLI `install/uninstall/status/diagnose`，写入前校验版本、哈希与锚点，备份/还原 SHA-256 校验，进程运行拦截，preload 自包含主世界注入）：`minimal` 已通过真实应用 CDP 沙箱回归；`full`（主进程菜单/对话框/托盘/辅助页面汉化）已通过合成测试与真实 asar 副本沙箱验证，真实应用界面验收待 T-M4-01。全量门禁 `npm run check` 已通过（13 套件 / 44 用例）。任务与接力流程见 [docs/TASKS.md](docs/TASKS.md) 与 [PROMPT.md](PROMPT.md)。

- 基线版本：Windows 版 Antigravity `2.43.1`（Electron `44.9.1`）
- 支持平台与政策：仅 Windows 10/11 x64 + Antigravity `2.43.1`（其他版本零写入拒绝）
- 项目版本：`0.9.0`（预发布，尚未发布 Release；人工验收完成后再升 `1.0.0`）

## 快速开始（源码运行，需 Node.js ≥20）

```bash
node patch/cli.mjs --help          # 查看命令与选项
node patch/cli.mjs diagnose        # 只读检查基线、版本、锚点与运行中进程
node patch/cli.mjs install         # 退出 Antigravity 后安装（默认 minimal 模式；--mode full 启用主进程壳层汉化）
node patch/cli.mjs status          # 查看安装状态与备份完整性
node patch/cli.mjs uninstall       # 校验备份并逐字节还原
npm run check                      # 词库校验 + 全部自动化测试
```

详细步骤与注意事项见 [docs/install-deploy.md](docs/install-deploy.md) 与 [docs/usage.md](docs/usage.md)。

## 交付形态

1. **补丁工具**：Node.js ESM 命令行工具 `patch/cli.mjs`（`install/uninstall/status/diagnose`、`--install-dir`/`--data-dir`/`--baseline`/`--mode`/`--json`），支持 `minimal` 与 `full` 模式，无 GUI；仅通过 GitHub 仓库/Release 分发（暂不发布 npm 包）。
2. **补充词库**：独立于官方的增量中文词库（主进程文案、HTML 模板、渲染层缺口覆盖项）与术语表，随工具安装并由注入层加载。
3. **版本适配清单**：按「应用版本 + 原始/补丁后文件 SHA-256 + 注入锚点」管理适配状态，自动更新后支持重打，不兼容版本安全拒绝且零写入。

## 文档导航

完整索引见 [docs/README.md](docs/README.md)。

| 文档 | 路径 | 说明 |
| --- | --- | --- |
| 项目说明 | [README.md](README.md) | 本文件：项目定位、状态、导航与合规声明 |
| 接力执行指令 | [PROMPT.md](PROMPT.md) | 唯一任务清单驱动的执行铁律、每轮流程、安全红线与分阶段验收命令 |
| 任务清单 | [docs/TASKS.md](docs/TASKS.md) | 未完成、受阻与待确认决策的唯一任务来源 |
| 交接状态 | [docs/STATE.md](docs/STATE.md) | 当前阶段、停点、已知坑与验收命令实测记录 |
| 需求说明 | [docs/requirements.md](docs/requirements.md) | 需求基线：范围、功能需求（FR-01～FR-12）、非功能需求、验收标准、里程碑与风险 |
| 应用分析报告 | [docs/application-analysis.md](docs/application-analysis.md) | 对 Antigravity 2.43.1 的安装结构、i18n 机制与未汉化缺口的实测分析 |
| M1 可行性验证报告 | [docs/m1-feasibility.md](docs/m1-feasibility.md) | PoC 实测记录与最终技术选型依据 |
| M2 词库治理报告 | [docs/m2-dictionary.md](docs/m2-dictionary.md) | 官方词条核验、缺口清单、四份词库结构与校验规则 |
| 架构设计说明 | [docs/architecture.md](docs/architecture.md) | 补丁面、注入层、词库层、生命周期状态机、安全与降级设计 |
| 安装与部署指南 | [docs/install-deploy.md](docs/install-deploy.md) | 用户侧安装/还原/更新重打目标流程、开发者环境、发布流程 |
| 使用说明 | [docs/usage.md](docs/usage.md) | 最终用户日常操作、语言切换、更新后处理，以及词库维护流程 |
| 开发规范 | [docs/development.md](docs/development.md) | 分支与提交、版本与变更记录、编码与词库规范、文档规范、安全红线 |
| 测试说明 | [docs/testing.md](docs/testing.md) | 测试分层、沙箱方法、测试矩阵、用例清单、验收指标与当前测试状态 |
| 常见问题说明 | [docs/faq.md](docs/faq.md) | 安装、语言切换、首屏闪烁、更新兼容、杀软与合规等常见问题 |
| 术语表 | [docs/glossary.md](docs/glossary.md) | 统一术语、界面译名、状态名、关键路径与配置键 |
| 版本变更记录 | [CHANGELOG.md](CHANGELOG.md) | 项目与文档变更历史（Keep a Changelog 风格） |

## 仓库结构

当前实际结构：

```text
antigravity-cn/
├─ README.md                    # 项目说明（本文件）
├─ PROMPT.md                    # 项目接力执行指令
├─ CHANGELOG.md                 # 版本变更记录
├─ VERSION                      # 项目版本号（0.9.0 预发布）
├─ LICENSE                      # MIT 许可（不含官方词条与 Antigravity 程序文件）
├─ package.json                 # 命令入口与脚本
├─ antigravity-cn.code-workspace # VS Code 多根工作区配置
├─ .gitignore                   # 忽略 .tmp/ 等本地临时产物
├─ docs/                        # 项目文档（索引见 docs/README.md）
├─ locales/zh-CN/               # M2 补充词库、术语表与白名单
├─ patch/cli.mjs                # M3 补丁器命令行入口
├─ patch/src/                   # M3 补丁核心与命令编排模块
├─ patch/runtime/               # M3 运行时注入脚本与翻译核心
├─ scripts/                     # 词库校验脚本与拆分后的校验模块
├─ tests/                       # 词库、翻译核心、运行时契约、集成与注入沙箱测试
├─ manifests/                   # 应用版本适配基线（2.43.1 实测）
└─ .tmp/                        # 本地临时/取证目录（已 gitignore，不入库）
```

`full` 模式（主进程菜单/对话框/托盘/辅助页面汉化）已实现：`dist/main.js` 锚点注入 + 新增 `agy-i18n-main.js`/`agy-i18n-main-menu.js`/`agy-i18n-main-shell.js` + 通知标题/托盘状态字面量替换；真实应用界面验收待 T-M4-01。

## 核心事实速查

| 项 | 值 |
| --- | --- |
| 应用安装目录 | `%LOCALAPPDATA%\Programs\antigravity` |
| 主进程补丁面 | `resources\app.asar`（`dist/main.js`、`dist/preload.js`、新增菜单模块等） |
| 内嵌 UI 服务 | `resources\bin\language_server.exe`（**不直接修改**） |
| 应用界面语言配置 | `%APPDATA%\Antigravity\app_storage.json` 的 `agy.locale` |
| 官方 zh-CN 词条 | `/i18n/zh-CN.json`，7,577 条，键与占位符 100% 对齐，默认被 `enable-i18n` 特性开关关闭 |
| 已验证启用路径 | `dist/preload.js` 注入主世界脚本，仅在本地 `GetMendelFlags` 响应帧中补入 `enable-i18n`，不开启 `devMode` 与 `enable-developer-mode` |
| 未汉化缺口 | 主进程菜单/对话框/托盘/向导/辅助页面（约 173 条启发式候选 + HTML 模板）与渲染层硬编码文案（约 247 条候选） |

## 参与与反馈

- 开始改动前请阅读 [docs/development.md](docs/development.md) 与 [docs/testing.md](docs/testing.md)。
- 提交问题请附 Antigravity 版本、补丁工具版本、复现步骤与脱敏后的诊断信息，**不要附带账号、Cookie、Token 等敏感数据**。
- 临时文件统一放在 `.tmp/`，不得写入仓库根目录，任务结束即清理。

## 许可

- 本项目代码与自译补充词库采用 [MIT 许可](LICENSE)。
- **不包含** Antigravity 官方程序文件与官方 zh-CN 词条；其权利归 Google 所有，不适用本项目许可，使用时须遵守 Google 相关条款。
- 本项目为非官方个人/社区工具，与 Google 无任何关联，不提供账号破解、去限制或绕过授权功能。
- 分发仅通过 GitHub 仓库/Release（不含任何 Antigravity 官方文件），不发布 npm 公共包。
