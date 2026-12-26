# 任务清单（TASKS）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/TASKS.md` |
| 版本 | v1.5 |
| 日期 | 2026-12-26 |
| 状态 | 现行（唯一任务清单；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/STATE.md`、`docs/requirements.md`、`docs/testing.md` |

本文件是唯一任务清单，只保留未完成与受阻项。已完成阶段（M0/M1/M2）、M3 已落地部分（`minimal` CLI/编排/测试/真实基线）、M4 已完成部分（`minimal` 真实应用 CDP 沙箱回归、发布材料与文档定稿）的交付物、结论与证据见 `docs/requirements.md` §8、`docs/m1-feasibility.md`、`docs/m2-dictionary.md`、`docs/testing.md` §2.1 与 `CHANGELOG.md`，不在本文件重复维护已完成进度。

## 1. 未完成且未被阻塞（按执行顺序）

| 编号 | 任务 | 关联 | 验收方式 |
| --- | --- | --- | --- |
| T-M3-05 | `full` 模式主进程壳层实现：主进程菜单/对话框/托盘/更新提示/辅助页面汉化（`dist/main.js` 锚点注入菜单重建、主进程词条 `main.json` 270 条、字面量与 HTML 模板替换）与配套单测；完成后方可从 0.9.0 升 1.0.0 | FR-04～FR-07，`docs/architecture.md` §3.3 | 含 `--mode full` 的沙箱安装/还原/不兼容拒绝回归；T-MENU/T-SHELL 用例逐项验证 |
| T-M4-01 | 真实应用端到端回归与手工验收（剩余部分）：`minimal` 模式 CDP 沙箱回归已完成（2026-12-26，证据见 `docs/testing.md` §2.1）；剩余 T-I18N-02/03/04（设置页语言切换/横幅交互/`agy.locale`）、T-MENU/T-SHELL（依赖 `full` 模式）、T-DOM-05/06、T-PERF-02 原版启动增量对照、T-SAFE-01/02/04 故障注入与网络检查、已登录真实 profile 验证 | `docs/requirements.md` §7，`docs/testing.md` §6～§8 | 逐项记录命令输出/哈希/CDP 断言/截图；真实安装目录与用户数据哈希前后一致 |
| T-M5-01 | 持续维护：跟随 Antigravity 新版本维护词库、适配清单与注入锚点 | FR-10 | 新版本沙箱重打与回归通过 |

## 2. 受阻（需用户决策或外部条件）

| 编号 | 任务 | 阻塞原因 | 所需决策 |
| --- | --- | --- | --- |
| T-M2-01 | 词库人工终审：`locales/zh-CN/` 词条当前全部为 `ai-reviewed` | 需人工按 `docs/glossary.md` 与官方词条终审并改标 `reviewed` | 确认审校范围、责任人与是否接受 AI 辅助初译（`docs/requirements.md` §10 第 4 条） |

## 3. 待确认决策（暂停并弹窗，不写死口径）

已确认（2026-12-26，见 `docs/requirements.md` §0 与 §10）：许可 MIT；仅通过 GitHub 仓库/Release 分发（不发布 npm）；支持政策仅 Windows 10/11 x64 + Antigravity 2.43.1；版本 `0.9.0` 预发布（`full` 模式与人工验收后再升 `1.0.0`）。

仍待确认的事项：是否需要图形界面/包装脚本（§10 第 1 条后续）、是否提供守护模式（第 3 条）、词库人工终审责任与流程（第 4 条）；以及 `full` 模式的实现范围与排期。
