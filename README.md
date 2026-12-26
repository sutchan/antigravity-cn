# Antigravity 简体中文汉化（antigravity-cn）

面向 Windows 版 **Google Antigravity Hub**（Electron 桌面应用）的简体中文汉化项目：通过可逆的本地补丁工具与增量补充词库，启用应用内置的官方 zh-CN 语言包，并补齐 Electron 主进程壳与渲染层硬编码英文的汉化缺口。

> **非官方声明**：本项目为个人/社区本地化工具，与 Google 无任何关联，未获 Google 认可或授权；不提供账号破解、去限制或任何绕过授权的功能。应用内置官方词条的再分发须遵守 Google 相关条款，本项目在运行时读取用户本机已有的官方词条，详见 [docs/requirements.md](docs/requirements.md) 与 [docs/faq.md](docs/faq.md)。

## 当前状态

| 阶段 | 内容 | 状态 |
| --- | --- | --- |
| M0 需求基线 | 应用分析、需求定稿 | 已完成 |
| M1 可行性验证（PoC） | 官方 zh-CN 启用路径、主进程中文菜单、更新重打流程、注入层词库增强 | 已完成（见 [docs/m1-feasibility.md](docs/m1-feasibility.md)） |
| M2 词库建设 | 官方词条核对、渲染层缺口清单、主进程/模板词条提取、补充词库与术语定稿 | 进行中（成果尚未提交） |
| M3 补丁器实现 | 检测/备份/安装/还原/状态/重打/诊断与 CLI | 规划中 |
| M4 回归与发布 | 全量验收回归、使用说明与免责声明定稿 | 规划中 |
| M5 持续维护 | 跟随 Antigravity 新版本适配 | 规划中 |

**当前仓库仅包含文档，尚无可安装的补丁工具。** 补齐安装工具前的具体命令与时序以规划文档为准，并会在 M3 实现后同步修订。

- 基线版本：Windows 版 Antigravity `2.43.1`（Electron `44.9.1`）
- 支持平台：Windows 10/11 x64（macOS/Linux 预留架构，不在本期范围）
- 项目阶段版本：`0.1.0`（文档基线，未发布）

## 交付形态

1. **补丁工具**：命令行优先（可附 `.bat`/`.ps1` 包装），负责安装检测、版本与哈希校验、备份、补丁安装、卸载还原、更新后重打、诊断与日志；最终技术栈尚待 M3 拍板（见需求文档 §10）。
2. **补充词库**：独立于官方的增量中文词库（主进程文案、HTML 模板、渲染层缺口覆盖项）与术语表，随工具安装并由注入层加载。
3. **版本适配清单**：按「应用版本 + 原始/补丁后文件 SHA-256 + 注入锚点」管理适配状态，自动更新后支持重打，不兼容版本安全拒绝且零写入。

## 文档导航

完整索引见 [docs/README.md](docs/README.md)。

| 文档 | 路径 | 说明 |
| --- | --- | --- |
| 项目说明 | [README.md](README.md) | 本文件：项目定位、状态、导航与合规声明 |
| 需求说明 | [docs/requirements.md](docs/requirements.md) | 需求基线：范围、功能需求（FR-01～FR-12）、非功能需求、验收标准、里程碑与风险 |
| 应用分析报告 | [docs/application-analysis.md](docs/application-analysis.md) | 对 Antigravity 2.43.1 的安装结构、i18n 机制与未汉化缺口的实测分析 |
| M1 可行性验证报告 | [docs/m1-feasibility.md](docs/m1-feasibility.md) | PoC 实测记录与最终技术选型依据 |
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
├─ CHANGELOG.md                 # 版本变更记录
├─ antigravity-cn.code-workspace # VS Code 多根工作区配置
├─ .gitignore                   # 忽略 .tmp/ 等本地临时产物
├─ docs/                        # 项目文档（索引见 docs/README.md）
└─ .tmp/                        # 本地临时/取证目录（已 gitignore，不入库）
```

规划中的代码结构（需求文档 §6.1，实际路径在 M2/M3 定稿）：

```text
patch/        # 补丁工具源码（M3）
locales/      # 补充词库、术语表与校验配置（M2）
manifests/    # 应用版本适配清单（M2/M3）
tests/        # 词条校验、补丁生命周期与回归测试（M2/M3）
```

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

开源许可证与发布渠道尚未定稿（见需求文档 §10 待确认事项）；在许可证确定前，默认保留所有权利，请勿在未获许可的情况下再分发。
