# 任务清单（TASKS）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/TASKS.md` |
| 版本 | v2.9 |
| 日期 | 2027-01-01 |
| 状态 | 现行（唯一任务清单；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/STATE.md`、`docs/requirements.md`、`docs/testing.md` |

本文件只保留未完成与受阻项。已完成阶段（M0～M4 核心）与各版本交付物见 `CHANGELOG.md`、`docs/requirements.md` §8 与 `docs/testing.md`，不在本文件重复维护。v2.0.0（Rust 重构版）、v2.0.1（审查修复与模块拆分）、v2.0.2（沙箱复验证据回填与发布产物重建）、v2.0.3（T-LOC-06 官方词条键变化检测）与 v2.0.4（全量代码审查修复，当前版本）已交付：单一二进制 `agcn`、14 个 Rust 集成测试文件 / 66 用例、文档/CI/落地页同步，详见 `CHANGELOG.md` [2.0.3]/[2.0.2]/[2.0.1]/[2.0.0] 与 `docs/STATE.md`。2026-12-29 另落地「CI 循环验证」工程机制（`scripts/ci-loop.mjs`、`scripts/ci-loop/*.mjs`、`scripts/ci-loop.config.json`、`.githooks/post-commit`、`docs/CI循环验证.md`，不新增本文任务条目、不升版本号，见 `CHANGELOG.md [Unreleased]` 与 `docs/STATE.md` §4.3）。

## 1. 未完成且未被阻塞（按执行顺序）

| 编号 | 任务 | 关联 | 验收方式 |
| --- | --- | --- | --- |
| T-M4-01 | 真实应用端到端回归与手工验收（剩余人工边界）：`agcn audit-boundaries` 已完成 8 类系统 UI 词库覆盖与 13 项注入符号的静态审计；`minimal` 与 `full` 真实应用隔离沙箱回归已完成（`docs/testing.md` §2.1～§2.4）；1.0.5 已补齐故障注入（T-SAFE-01 通过；T-SAFE-04 变体通过，该轮真实 `zh-CN.json` 请求失败未取得有效证据，已于 2.0.1 周期复验通过，§2.8）、网络抓包与存储核对（T-SAFE-02 通过）及真实引导页运行时 DOM 抽样 19/19（T-DOM-05/06 引导页段，§2.7）。剩余需登录态或桌面交互的项：T-I18N-02/03/04（设置页语言切换/横幅交互/`agy.locale`）、T-SHELL-01～04/06/07（真实系统对话框、托盘点击、系统通知、SSH/远程/设备授权/计算机使用问答）、T-MENU-03 真实 WSL 菜单项（本机安全策略阻止 `wsl.exe`）、T-DOM-05/06 聊天区与已登录主界面抽样、T-SAFE-05 全量哈希对比。已闭环（2026-12-29，§2.8）：T-MENU-04 主进程菜单钩子抛错降级（`v4-menu-fault.asar` 真实应用沙箱，三钩子均抛错 → 官方英文菜单保留、无异常无白屏）与 T-SAFE-04 真实 `zh-CN.json` 请求失败低负载复验（Fetch 拦截 → 自动回退官方 `en.json`，主进程菜单仍中文）；两项在 `docs/testing.md` §2.8 记为已验证 | `docs/requirements.md` §7，`docs/testing.md` §2.3/§2.4/§2.7/§2.8/§6～§8 | 继续在隔离副本逐项记录命令输出/哈希/CDP 断言/截图；真实安装目录与用户数据哈希前后一致 |
| T-M5-01 | 持续维护：跟随 Antigravity 新版本维护词库、适配清单与注入锚点 | FR-10 | 新版本沙箱重打与回归通过 |

## 2. 受阻（需用户决策或外部条件）

| 编号 | 任务 | 阻塞原因 | 所需决策 |
| --- | --- | --- | --- |
| T-M2-01 | 词库人工终审：`locales/zh-CN/` 词条当前全部为 `ai-reviewed` | 流程已确认（抽查确认后统一改标 `reviewed`）；待用户用 `agcn review-lexicon --out <文件>` 生成对照表并完成抽查确认，未抽查词条仍依赖 AI 初译并在文档如实说明 | 用户抽查结果确认（`docs/requirements.md` §0 与 §10 第 4 条） |

## 3. 待确认决策（暂停并弹窗，不写死口径）

已确认（见 `docs/requirements.md` §0 与 §10）：许可 MIT；仅通过 GitHub 仓库/Release 分发（不发布 npm）；支持政策仅 Windows 10/11 x64 + Antigravity 2.43.1；工具形态维持 CLI，不提供图形界面也不提供 `.cmd`/`.ps1` 包装脚本（§10 第 1 条）；不提供守护模式，更新后用户手动重跑 `install`，已有 `repatch-after-update` 检测与提示（第 3 条）；词库人工终审采用「抽查确认后统一改标 `reviewed`」流程（第 4 条）；当前版本 `2.0.3`（首个正式版本 `1.0.0` 于 2026-12-26 发布）。

仍待确认：无（工具形态、守护模式、词库终审流程三项已于 2026-12-28 确认）；`T-M2-01` 待用户抽查确认（§2）；`T-LOC-06`（官方 `zh-CN.json` 键变化检测）已于 2026-12-29 随 2.0.3 实现并经 `tests/official_check.rs` 验证，见 `docs/testing.md` §6.1。
