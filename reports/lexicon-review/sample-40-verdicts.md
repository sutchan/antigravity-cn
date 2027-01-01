# 抽样复核结论（T-M2-01，sample=40，seed=20270101）

| 项目 | 内容 |
| --- | --- |
| 生成日期 | 2027-01-01 |
| 抽样来源 | `reports/lexicon-review/lexicon-review-sample-40.md`（`agcn review-lexicon --kind all --sample 40 --seed 20270101`） |
| 复核范围 | `main.json` 40 / 270 条 + `renderer-extra.json` 40 / 197 条（术语表 30 条状态为 `official`，不在本轮） |
| 核对方式 | 逐条比对英文原文、中文译文、占位符集合、术语表约定（`glossary.json` 的 8 条约定）与状态字段；并用脚本核对对照表与词库逐字段一致（`MAIN_SAMPLED=40 REND_SAMPLED=40` / `DOC_MATCHES_LEXICON`） |
| 结论 | **80 条抽样全部通过**（无占位符缺失、无术语违背、无保留英文误译、标点与省略号符合约定）；另列 4 条润色候选，均不构成缺陷，本轮不改译文 |
| 改标执行 | 2027-01-01 经用户「继续」授权，已把抽样命中的 40 条 `main` 与 40 条 `renderer-extra` 的 `status` 改为 `reviewed`（`agcn validate` 通过）；`main.json` 现 `reviewed` 40 / `ai-reviewed` 230，`renderer-extra.json` 现 `reviewed` 40 / `ai-reviewed` 157；`tests/lexicon_tools.rs` 四处状态断言同步，两份对照表已重新生成 |
| 未改部分 | 4 条润色候选的 `zh` 未改动；剩余 387 条仍为 `ai-reviewed` |

## 逐条判定

| 分组 | 条数 | 通过 | 不通过 | 判定说明 |
| --- | --- | --- | --- | --- |
| main.json 抽样 | 40 | 40 | 0 | 菜单/托盘/对话框/远程与 SSH/向导等模块译文与官方术语一致；`{count}`/`{label}`/`{host}`/`{who}`/`{key}`/`{reason}`/`{distro}`/`{folderDistro}`/`{activeDistro}`/`{fileName}`/`{base}`/`{title}` 占位符集合与英文完全一致 |
| renderer-extra.json 抽样 | 40 | 40 | 0 | 片段型词条（`Show all (`、`For corp passwords (such as`、`Avoid uploading highly sensitive data … Make sure you have the`）保留原文形态、仅映射可见文本；`Skill`/`Fork`/`Best of N`/`CitC`/`Cog`/`UAC` 等按约定保留英文 |

## 润色候选（不构成缺陷，未改动）

| key / 英文 | 现译文 | 建议 | 理由 |
| --- | --- | --- | --- |
| `popup.security.secureTitle`（Connection is secure） | 连接安全 | 连接是安全的 | Chromium 中文包对同一语义用“连接是安全的”，短语读感更完整；改动会影响证书弹窗文案，需真实桌面弹窗复验 |
| `tray.computer.notification.needsConfirmation`（An agent needs your confirmation） | 智能体需要您的确认 | 智能体需要你确认 | 托盘通知一行显示，去掉“的”可省 1 字符；与 `wizard.*` 的“您”人称存在内部不一致，需统一口径后再改 |
| `remote.signIn.detail`（… your organization's Google Cloud account.） | 您的组织的 Google Cloud 账号 | 贵组织的 Google Cloud 账号 | “您的组织的”连用两个“的”，改为“贵组织”更顺；属风格问题，非误译 |
| `Allow Next Non-Corp Prompt` | 允许下一个非公司密码提示 | 保持不变，建议补 `note` 说明 | 译文补出“密码”来自上下文（同屏 `For corp passwords`），语义正确；建议在词库 `note` 注明推断依据，避免后续误判为过译 |

## 若要按抽样范围改标 `reviewed`（2027-01-01 已执行）

1. 仅把抽样命中的 40 条 `main.*` 与 40 条 `renderer-extra.*` 的 `status` 改为 `reviewed`，其余 387 条保持 `ai-reviewed`；
2. 同步 `tests/lexicon_tools.rs` 的 4 处状态断言（`ai-reviewed` 270→230、197→157；`unreviewedEntries` 467→387；`status=reviewed` 的渲染层过滤不再为 0）；
3. 重新生成 `lexicon-review-full.md` 与 `lexicon-review-sample-40.md`（状态列会变为 `reviewed`）；
4. 运行 `agcn validate` + 全量门禁，并在 `docs/TASKS.md` T-M2-01 写明“reviewed 依据抽样复核，未做全量人工逐条”。

> 说明：`reviewed` 口径已于 2027-01-01 随全量复核更新（见 `locales/zh-CN/glossary.json` 约定 8 与 `full-review-verdicts.md`）——复核通过即 `reviewed`，人工逐条抽查尚未执行。
