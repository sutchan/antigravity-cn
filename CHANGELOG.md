# 版本变更记录（CHANGELOG）

本文件记录 antigravity-cn 项目的所有重要变更。格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循语义化版本（SemVer）。

> 说明：项目当前处于 `0.x` 开发阶段，`0.1.0` 为文档基线版本，不包含可安装的补丁工具；首个可安装版本将在 M3 完成后编号。变更类型：`Added`（新增）、`Changed`（变更）、`Deprecated`（弃用）、`Removed`（移除）、`Fixed`（修复）、`Security`（安全）。

## [Unreleased]

### Added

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

### Changed

- `docs/requirements.md`：补充 M1 已实测结论（§6.4），同步状态表、关联文档与里程碑 M1 完成标记。

## [0.1.0] - 2026-12-26

### Added

- 初始化仓库：添加 `.gitignore`（忽略 `.tmp/`）与 VS Code 工作区配置 `antigravity-cn.code-workspace`。
- 新增应用分析报告 `docs/application-analysis.md`：基于 Antigravity `2.43.1` / Electron `44.9.1` 的安装结构、i18n 机制（7,577 条官方 zh-CN 词条、`enable-i18n` 门控）与未汉化缺口分析。
- 新增需求基线 `docs/requirements.md`：确定交付形态、汉化范围、平台版本与词库策略四项决策，定义 FR-01～FR-12、非功能需求、验收标准、里程碑（M0～M5）与风险缓解。
