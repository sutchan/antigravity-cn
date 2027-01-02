# 项目文档索引

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/README.md` |
| 版本 | v2.3 |
| 日期 | 2026-12-29 |
| 状态 | 现行（新增/调整文档时同步维护） |
| 关联文档 | 全部项目文档 |

本文件是 antigravity-cn 文档体系的唯一索引入口，说明每份文档的定位、读者、状态与维护约定。各文档正文如与本索引描述不一致，以正文及需求基线为准，并应及时修正本索引。

## 1. 文档清单

| 文档 | 路径 | 主要读者 | 定位与内容 | 状态 |
| --- | --- | --- | --- | --- |
| 项目说明 | [`README.md`](../README.md) | 所有人 | 项目定位、当前进展、交付形态、文档导航、核心事实、合规声明 | 现行 |
| 接力执行指令 | [`PROMPT.md`](../PROMPT.md) | 执行者/AI | 唯一任务清单驱动的执行铁律、每轮流程、安全红线与分阶段验收命令 | 现行 |
| 任务清单 | [`TASKS.md`](TASKS.md) | 执行者/AI | 未完成、受阻与待确认决策的唯一任务来源 | 现行 |
| 交接状态 | [`STATE.md`](STATE.md) | 执行者/AI | 当前阶段、停点、已知坑与验收命令实测记录 | 现行 |
| 需求说明 | [`requirements.md`](requirements.md) | 产品/开发/测试 | 需求基线：已确认决策、范围、FR-01～FR-12、NFR、技术方案、验收标准、里程碑、风险与待确认事项 | 定稿 |
| 应用分析报告 | [`application-analysis.md`](application-analysis.md) | 开发/维护者 | Antigravity 2.43.1 安装与启动链路、官方 i18n 机制、未汉化缺口、关键存储键 | 证据基线（对应 2.43.1） |
| M1 可行性验证报告 | [`m1-feasibility.md`](m1-feasibility.md) | 开发/测试 | 四项 PoC 实测结论、数据与限制、最终技术选型、遗留事项 | 已完成（PoC 证据） |
| M2 词库治理报告 | [`m2-dictionary.md`](m2-dictionary.md) | 开发/词库维护者 | 官方词条核验、渲染层/主进程缺口清单、四份词库结构与字段约定、校验规则与已知限制 | 已完成（词条 `reviewed`，复核记录见 `reports/lexicon-review/`） |
| 架构设计说明 | [`architecture.md`](architecture.md) | 开发/测试/维护者 | 分层架构、补丁面与注入点、运行时链路、词库结构、生命周期状态机、降级与安全设计 | 现行（`minimal` 与 `full` 模式均已实现） |
| 安装与部署指南 | [`install-deploy.md`](install-deploy.md) | 用户/开发/发布者 | CLI 命令与选项、安装/还原/重打流程、备份路径、沙箱要求、发布策略（MIT / GitHub / 2.43.1） | 现行 |
| 使用说明 | [`usage.md`](usage.md) | 最终用户/词库维护者 | 日常使用、语言切换、自动更新后处理、还原、词库维护、诊断、许可与免责声明 | 现行 |
| 开发规范 | [`development.md`](development.md) | 贡献者/维护者 | 分支与提交、版本与变更记录、编码与词库规范、文档规范、安全红线、评审清单 | 现行 |
| CI 循环验证 | [`CI循环验证.md`](CI循环验证.md) | 开发/维护者/AI | 提交后自动推送并轮询 GitHub Actions `CI` 与 Vercel 落地页部署；失败生成诊断报告供修正代理消费，含停止条件、凭据说明、`status` 协议与安全红线 | 现行 |
| 测试说明 | [`testing.md`](testing.md) | 开发/测试 | 测试分层、沙箱方法、矩阵、用例清单、当前测试状态与证据、验收指标与缺陷流程 | 现行（15 个集成测试文件 / 72 用例） |
| 常见问题说明 | [`faq.md`](faq.md) | 所有用户 | 常见疑问与官方/实测依据的解答 | 现行（随问题积累更新） |
| 术语表 | [`glossary.md`](glossary.md) | 所有人 | 统一术语、界面译名、生命周期状态、关键路径与配置键 | 现行 |
| 版本变更记录 | [`../CHANGELOG.md`](../CHANGELOG.md) | 所有人 | 按版本记录新增/变更/修复 | 现行 |
| 社区健康文件 | [`.github/CONTRIBUTING.md`](../.github/CONTRIBUTING.md) 等 | 贡献者/用户/维护者 | GitHub 社区健康文件（`.github/`）：贡献指南、行为准则、安全策略、支持指南、治理说明、CODEOWNERS 与 Issue/PR 模板 | 现行 |

## 2. 阅读路径建议

- **首次了解项目**：`README.md` → `docs/requirements.md` §1～§3 → `docs/faq.md`。
- **准备开发或评审**：`docs/architecture.md` → `docs/m1-feasibility.md` → `docs/development.md` → `docs/testing.md`。
- **词库建设（M2）**：`docs/requirements.md` §4（FR-03/FR-08）→ `docs/architecture.md` §5 → `docs/glossary.md` → `docs/usage.md` §4 → `docs/testing.md` §6。
- **安装/还原/排障**：`docs/install-deploy.md` → `docs/usage.md` → `docs/faq.md`。
- **CI 循环与自动修正**：`docs/CI循环验证.md` → `docs/STATE.md` §4.3。
- **接力执行**：`PROMPT.md` → `docs/TASKS.md` → `docs/STATE.md` → `docs/requirements.md` §7/§8。

## 3. 文档状态约定

| 状态 | 含义 |
| --- | --- |
| 定稿 | 经需求方确认，作为后续设计与实现基线；变更需记入 CHANGELOG 并评估追溯影响 |
| 已完成（PoC 证据） | 对应阶段的实测记录，作为技术选型依据；不代表正式工具已实现 |
| 现行 | 随项目进展持续维护的常青文档 |
| 规划口径 | 描述目标形态，相关工具/功能尚未实现；实现后必须回写为实际行为 |
| 待定 | 尚未拍板的事项，已列明选项与影响，不得在正文中擅自写死 |

## 4. 单一事实来源与防漂移约定

1. **需求基线**以 `docs/requirements.md` 为准；范围、优先级、验收指标不在此处或其他文档另起一套口径。
2. **应用事实**（路径、哈希、词条数、门控逻辑）以 `docs/application-analysis.md` 与 `docs/m1-feasibility.md` 的实测记录为准；若新版本实测不同，更新证据文档并在 CHANGELOG 标注。
3. **架构与实现选型**以 `docs/architecture.md` 为准；未拍板事项集中列在该文「待定决策」并回链需求文档 §10。
4. **术语与译名**以 `docs/glossary.md` 及官方词条为准；新术语先登记再使用。
5. **版本历史**只记录在 `CHANGELOG.md`，其他文档不重复维护版本日志。
6. **任务与状态**统一在 `docs/TASKS.md`（唯一任务清单）与 `docs/STATE.md`（交接状态）中更新；里程碑与已完成阶段摘要见 `docs/requirements.md` §8，不在多处维护互相矛盾的进度列表。
7. 所有文档使用统一的头部信息表（文档路径、版本、日期、状态、关联文档）；每次实质性修改递增本文档版本并同步 `CHANGELOG.md`（未发布变更记入 `[Unreleased]`，发布时归档为对应版本小节）。

## 5. 文档维护流程

1. 修改前确认目标文档是否为该主题的唯一事实来源；若是引用关系，优先修改源文档。
2. 涉及事实数据时，必须给出实测/官方来源（命令输出、脚本结果或官方词条检索），不得凭经验估算。
3. 文档只描述可核实的内容；尚未实现的能力明确标注「规划」或「待定」，不得写成已具备。
4. 完成后检查：交叉链接、术语一致性、与需求编号（FR/NFR）的对应、CHANGELOG 是否登记。
5. 临时分析脚本与取证输出放 `.tmp/`，任务结束即清理；需要长期保留的证据摘要写入对应文档或测试断言。
