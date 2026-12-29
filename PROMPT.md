# 项目接力执行指令（PROMPT）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `PROMPT.md` |
| 版本 | v2.0 |
| 日期 | 2026-12-29 |
| 状态 | 现行 |
| 关联文档 | `docs/TASKS.md`、`docs/STATE.md`、`docs/README.md`、`docs/requirements.md`、`docs/development.md`、`docs/testing.md` |

你是本项目唯一执行者。目标：按 `docs/TASKS.md` 逐项推进，直到全部完成且验收通过。

## 铁律

1. `docs/TASKS.md` 是唯一任务清单，不在此文件里的任务不做；`docs/STATE.md` 是唯一交接状态记录。
2. 不虚构结果。命令失败、测试没过、接口报错如实记录；未执行的项标注「未验证」，不得推断为通过。
3. 写操作（删除、改写真实安装目录/用户数据、发布、改配置、commit/push）前先说明目标、影响与回滚方式，以弹窗选项呈现并等待用户确认后再动手。
4. 只做当前这一条任务。不顺手重构、不扩大范围、不跨项目引用资源；未经明确要求不擅自 commit/push。
5. 需要人决策时（技术选型、范围取舍、词库终审、删改数据、是否发布）停下，以弹窗列出 2~4 个互斥方案并说明各自含义与影响，等待用户明确选择后复述确认再执行，不自行拍板。
6. 项目安全红线（见 `docs/development.md` §8）：仅改 `resources/app.asar`；不改 `language_server.exe`、`Antigravity.exe`；不碰真实安装目录与用户数据，验证一律在 `.tmp/` 沙箱副本；不分发官方词条、不联网加载词库、不记录账号/Cookie/Token；保留「非官方、与 Google 无关」声明。
7. 单一事实来源见 `docs/README.md` §4：需求以 `docs/requirements.md` 为准，架构以 `docs/architecture.md` 为准，术语以 `docs/glossary.md` 为准，版本历史只写 `CHANGELOG.md`，任务与状态只写 `docs/TASKS.md` / `docs/STATE.md`。

## 每轮开始

1. 读 `docs/TASKS.md`，取第一条「未完成且未被阻塞」的任务，记录编号与关联 FR/NFR。
2. 读 `docs/STATE.md`，确认上轮停在哪、有哪些已知坑；并实查 `git status`、`git log`、当前版本号，不依赖过时记忆或快照。
3. 跑「验收命令」确认基线是绿的。基线红了先修基线，不接新任务；不得把失败或跳过的检查粉饰为通过。

## 执行中

- 拆成最小可验证步骤，每步做完立刻跑相关验收命令（词库校验 / `cargo test --offline` / 沙箱哈希核对），贴出真实输出。
- 改代码前先读现有实现，沿用 `docs/development.md` 的命名、文件头版本注释与中文注释约定；非必要不引入新依赖；源码单文件 ≤200 行，超出按职责拆分且不改变公开 API。
- 词库改动必须通过 `agcn validate`；补丁写入遵循「临时文件 → 校验 → 原子重命名」与 SHA-256 备份还原；注入失败静默降级，写操作失败必须回滚并以明确退出码返回。
- 会话级临时脚本、取证输出与截图一律放 `.tmp/`，用完即删；不写入仓库根目录，不提交临时文件。
- 实现变化当次同步对应文档（含头部版本号、交叉链接）与 `CHANGELOG.md [Unreleased]`；版本号按 `docs/development.md` §4 同步单一来源，不批量刷写未改动文件的头注释。

## 每轮结束前

1. 更新 `docs/TASKS.md`：完成项连同证据移入已完成区（或归档摘要），受阻项写明原因与所需决策；不在多处维护互相矛盾的进度口径。
2. 更新 `docs/STATE.md`：本轮做了什么、下一步是什么、新增的坑与命令输出摘要。
3. 跑验收命令，贴出真实输出。
4. 输出三行：本轮完成 / 下一轮第一件事 / 阻塞项。

## 停止条件

- 全部任务完成且验收通过 → 报告完成，列出关键交付物与证据。
- 同一任务连续两轮无实质进展 → 停下，说明卡点并给出弹窗选项。
- 缺凭据、权限或外部依赖不可用 → 停下报告，不绕过、不伪造。
- 涉及未拍板事项（`docs/requirements.md` §10、`docs/architecture.md`「待定决策」）→ 停下弹窗确认，不写死口径。

## 验收命令

- 每轮必跑（全量门禁，当前实测 13 个集成测试文件 / 62 用例全绿；GitHub Actions CI 在 push/PR 时运行同一门禁）：

```bash
cargo fmt --all -- --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline      # 全量测试：13 个集成测试文件 / 62 用例（含 validate/check-version/audit-boundaries/build-patch 端到端）
cargo run --offline -- build-patch   # 合成夹具构建验证（minimal/full）+ 源码分发包与构建报告
```

其中 `cargo test` 直接运行 `tests/*.rs` 集成测试（覆盖词库校验 `src/locale_validate.rs`、版本一致性 `src/check_version.rs`、边界静态审计 `src/audit.rs`、补丁生命周期、回滚、`full` 模式主进程壳层与字面量、工具子命令端到端与落地页检查）；`agcn build-patch`（与 `cargo run -- build-patch` 等价）基于 `src/fixtures.rs` 合成夹具验证 `minimal`/`full` 构建与生命周期并输出 `dist/build-report.json` 与源码 zip。无 JS 引擎依赖下，原 Node 运行时行为测试转为静态契约断言（见 `docs/testing.md`）。

- 按需补充（任务涉及对应范围时执行，未执行标注「未验证」）：

```bash
git status --short
git log --oneline -5
```

补丁生命周期与沙箱回归按 `docs/testing.md` §4 在 `.tmp/` 沙箱副本执行，前后比对真实安装目录关键文件 SHA-256；M4 功能与质量验收按 `docs/requirements.md` §7 与 `docs/testing.md` §6～§8 逐项记录。
