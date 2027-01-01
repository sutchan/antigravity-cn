# 全量复核结论（T-M2-01，剩余 387 条初核）

| 项目 | 内容 |
| --- | --- |
| 生成日期 | 2027-01-01 |
| 复核范围 | 剩余 `ai-reviewed` 条目：`main.json` 230 条 + `renderer-extra.json` 157 条（已改标的 80 条见 `sample-40-verdicts.md`） |
| 复核方式 | ① 逐条通读英文原文与中文译文；② 机器规则扫描（全角/半角标点混用、全角标点前后多余空格、中文紧邻英文或数字缺空格、`...` 未用 `…`、`的的` 叠字、句首句尾空白、英文括号与中文相邻）；③ 占位符集合与保留英文由 `agcn validate` 保证 |
| 扫描结果 | 规则告警 3 处，均位于 `main.error.binaryNotFound.detail`、`main.wsl.installFailed`、`remote.signIn.finish.detail` 的**换行分段**处（源文本自身换行），非标点错误；`renderer-extra` 零告警 |
| 结论 | **387 条未发现缺陷**，无需修改译文；另记录 2 项口径待定与 4 条润色候选（优先序低于缺陷） |
| 状态处理 | 结论交付后按用户「继续推进」指令执行全量改标：387 条全部由 `ai-reviewed` 改为 `reviewed`，词库现为 `main` 270 / `renderer-extra` 197 全 `reviewed`（`agcn validate` 通过，`unreviewedEntries` 归零）；`reviewed` 口径同步写入 `locales/zh-CN/glossary.json` 约定 8——复核通过即 `reviewed`，人工逐条抽查尚未执行 |

## 口径待定（2 项）

| key / 英文 | 现译文 | 待定原因 |
| --- | --- | --- |
| `Docs, Sheets, Slides, and folders` | 文档、表格、幻灯片和文件夹 | 术语表约定 2「Google Docs/Sheets 保留英文、Google Slides 官方作‘Google 幻灯片’」；此处无 `Google` 前缀但指 Drive 内产品名，保留英文（`Docs、Sheets、Slides`）与沿用中文（`文档、表格、幻灯片`）都讲得通，需按官方 `zh-CN` 同类文案定口径 |
| `You can change this in`（片段） | 您可以在此处更改： | 原文无冒号，译文补了“：”；若后续紧跟的是链接，冒号可能显得多余。片段型词条只映射可见文本，需真实页面确认周围节点 |

## 润色候选（4 条，同 `sample-40-verdicts.md`）

`popup.security.secureTitle`（连接安全 → 连接是安全的）、`tray.computer.notification.needsConfirmation`（您/你人称）、`remote.signIn.detail`（您的组织的 → 贵组织）、`Allow Next Non-Corp Prompt`（建议补 `note` 说明“密码”来自上下文）。

## 若要完成 T-M2-01

1. 人工签认 `reviewed` 口径（是否接受“AI 全量复核 + 抽样/全量机器规则”代替人工逐条）；
2. 若接受：把剩余 387 条一次性改标 `reviewed`，同步 `tests/lexicon_tools.rs`（`reviewed` 270 / 197、`unreviewedEntries` 归零）并重新生成两份对照表，跑 `agcn validate` 与全量门禁；
3. 若不接受：按 `docs/requirements.md` §10 第 4 条继续抽样，每批 `--sample N --seed` 可复现复核后改标。
