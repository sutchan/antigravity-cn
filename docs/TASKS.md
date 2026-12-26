# 任务清单（TASKS）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/TASKS.md` |
| 版本 | v1.2 |
| 日期 | 2026-12-26 |
| 状态 | 现行（唯一任务清单；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/STATE.md`、`docs/requirements.md`、`docs/testing.md` |

本文件是唯一任务清单，只保留未完成与受阻项。已完成阶段（M0/M1/M2）与本轮已完成项的交付物、结论与证据见 `docs/requirements.md` §8、`docs/m1-feasibility.md`、`docs/m2-dictionary.md` 与 `CHANGELOG.md`，不在本文件重复维护已完成进度。

## 1. 未完成且未被阻塞（按执行顺序）

| 编号 | 任务 | 关联 | 验收方式 |
| --- | --- | --- | --- |
| T-M3-01 | 补齐补丁器 CLI 入口与命令编排：`package.json` 的 `bin`/`start` 指向 `patch/cli.mjs`，该入口尚未落地；需串联检测/备份/安装/卸载/还原/状态/重打/诊断，复用 `patch/src/` 已有模块，并按 `agy-i18n-core.js` 契约内联展开 `renderer-flags.js` / `renderer-dom.js` | FR-09、FR-10、FR-11 | `npm run check`；沙箱副本执行安装/幂等/重打/不兼容/卸载并核对 SHA-256（`docs/testing.md` §6.2） |
| T-M3-02 | 建立版本适配基线清单 `manifests/`：记录 2.43.1 基线哈希与注入锚点，支持不兼容版本零写入拒绝 | FR-09、FR-10 | 清单结构校验 + 不兼容样本零写入断言（`docs/testing.md` §6.2） |
| T-M3-03 | 补齐 `tests/` 补丁生命周期集成测试：待 CLI 与适配清单落地后，按 `docs/testing.md` §6.2 在沙箱样本上断言安装/幂等/重打/不兼容/卸载与哈希；当前已建立词库校验、翻译核心与运行时契约骨架 | `docs/testing.md` §6.2～§6.5 | `npm run check` 包含生命周期用例并保持全绿 |
| T-M4-01 | 沙箱端到端回归与手工验收：官方 zh-CN 启用、主进程菜单/对话框/托盘/辅助页面、渲染层 DOM 翻译、性能与安全用例 | `docs/requirements.md` §7，`docs/testing.md` §6～§8 | 逐项记录命令输出/哈希/CDP 断言/截图；真实安装目录哈希前后一致 |
| T-M4-02 | 发布材料与文档定稿：使用说明、免责声明、许可与分发渠道回填，消除 `README.md` 状态表与 CHANGELOG 对代码落点的滞后 | `docs/requirements.md` §10 | 文档交叉链接与事实口径一致，`CHANGELOG.md` 登记 |
| T-M5-01 | 持续维护：跟随 Antigravity 新版本维护词库、适配清单与注入锚点 | FR-10 | 新版本沙箱重打与回归通过 |

## 2. 受阻（需用户决策或外部条件）

| 编号 | 任务 | 阻塞原因 | 所需决策 |
| --- | --- | --- | --- |
| T-M2-01 | 词库人工终审：`locales/zh-CN/` 词条当前全部为 `ai-reviewed` | 需人工按 `docs/glossary.md` 与官方词条终审并改标 `reviewed` | 确认审校范围、责任人与是否接受 AI 辅助初译（`docs/requirements.md` §10 第 4 条） |

## 3. 待确认决策（暂停并弹窗，不写死口径）

集中见 `docs/requirements.md` §10 与 `docs/architecture.md`「待定决策」：补丁工具最终技术栈与形态、是否接受改 `app.asar` 与轻量模式、守护模式、词库审校流程、发布渠道/许可/支持政策。涉及上述事项的任务须先经用户显式选择后再推进。
