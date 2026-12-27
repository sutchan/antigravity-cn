# 任务清单（TASKS）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/TASKS.md` |
| 版本 | v2.2 |
| 日期 | 2026-12-26 |
| 状态 | 现行（唯一任务清单；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/STATE.md`、`docs/requirements.md`、`docs/testing.md` |

本文件只保留未完成与受阻项。已完成阶段（M0～M4 核心）与各版本交付物见 `CHANGELOG.md`、`docs/requirements.md` §8 与 `docs/testing.md`，不在本文件重复维护。

## 1. 未完成且未被阻塞（按执行顺序）

| 编号 | 任务 | 关联 | 验收方式 |
| --- | --- | --- | --- |
| T-M4-01 | 真实应用端到端回归与手工验收（剩余人工边界）：`npm run check:boundaries` 已完成 8 类系统 UI 词库覆盖与 13 项注入符号的静态审计；`minimal` 与 `full` 真实应用隔离沙箱回归已完成（证据见 `docs/testing.md` §2.1～§2.4）。剩余需登录态或桌面交互的项：T-I18N-02/03/04（设置页语言切换/横幅交互/`agy.locale`）、T-SHELL-01～04/06/07（真实系统对话框、托盘点击、系统通知、SSH/远程/设备授权/计算机使用问答）、T-MENU-03 真实 WSL 菜单项、T-DOM-05/DOM-06 运行时动态内容抽样、T-SAFE-01/02/04 故障注入与网络抓包 | `docs/requirements.md` §7，`docs/testing.md` §2.3/§2.4/§6～§8 | 继续在隔离副本逐项记录命令输出/哈希/CDP 断言/截图；真实安装目录与用户数据哈希前后一致 |
| T-M5-01 | 持续维护：跟随 Antigravity 新版本维护词库、适配清单与注入锚点 | FR-10 | 新版本沙箱重打与回归通过 |

## 2. 受阻（需用户决策或外部条件）

| 编号 | 任务 | 阻塞原因 | 所需决策 |
| --- | --- | --- | --- |
| T-M2-01 | 词库人工终审：`locales/zh-CN/` 词条当前全部为 `ai-reviewed` | 需人工按 `docs/glossary.md` 与官方词条终审并改标 `reviewed`；可用 `npm run review:lexicon` 生成可复现抽样的 en/zh 对照表（`--out` 落盘） | 确认审校范围、责任人与是否接受 AI 辅助初译（`docs/requirements.md` §10 第 4 条） |

## 3. 待确认决策（暂停并弹窗，不写死口径）

已确认（见 `docs/requirements.md` §0 与 §10）：许可 MIT；仅通过 GitHub 仓库/Release 分发（不发布 npm）；支持政策仅 Windows 10/11 x64 + Antigravity 2.43.1；当前版本 `1.0.4`（首个正式版本 `1.0.0` 于 2026-12-26 发布）。

仍待确认：是否需要图形界面/包装脚本（§10 第 1 条后续）、是否提供守护模式（第 3 条）、词库人工终审责任与流程（第 4 条）。
