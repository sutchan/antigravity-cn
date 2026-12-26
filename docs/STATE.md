# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v1.2 |
| 日期 | 2026-12-26 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md` |

## 1. 当前阶段与上轮停点

- 阶段：M3 补丁器实现进行中；M0/M1/M2 已完成（M2 词条待人工终审）。
- HEAD：`e1bda5a docs: 添加接力执行文档体系与任务清单`（接力执行文档与超行源码拆分已入库）；工作区含本轮未提交改动（`tests/` 骨架、`PROMPT.md` 全量验收口径、README/TASKS/STATE/CHANGELOG 与 `package.json` 同步），未经明确要求不 commit/push。
- 已落地的 M3 基础模块：`patch/src/`（asar、atomic、baseline、errors、hash、logger、manifest、paths、process-check）、`patch/runtime/`（agy-i18n-core、renderer、translator）、`package.json`（`bin`/`start` 指向 `patch/cli.mjs`）、`VERSION`（1.0.0）。
- 停点：`patch/cli.mjs` 与命令编排、`manifests/` 尚未建立，尚未形成可执行的补丁工具；`tests/` 已建立基础骨架（16 用例通过），生命周期集成测试待 CLI 落地后补齐。

## 2. 下一步

按 `docs/TASKS.md` 第一条未阻塞任务推进：**T-M3-01**（补齐 `patch/cli.mjs` 入口与命令编排）。每轮开始先实查 `git status`、`git log` 与版本号，再跑验收命令确认基线。

## 3. 已知坑与约束

- **验收基线**：`npm run check` 全绿（5 套件 / 16 用例）；`package.json` 的 `test` 脚本已改为 `node --test "tests/*.test.mjs"`，本机 Node 24 不接受 `node --test tests` 的目录参数。
- **真实安装目录禁写**：一切补丁与沙箱验证只能在 `.tmp/` 副本与隔离 profile 中进行，前后核对 `%LOCALAPPDATA%\Programs\antigravity` 关键文件 SHA-256。
- **词库状态**：`locales/zh-CN/` 四份文件全部通过 `npm run validate`，但条目为 `ai-reviewed`，待人工终审（T-M2-01，受阻）。
- **文档滞后**：`README.md`、`docs/README.md` 与 `CHANGELOG.md [Unreleased]` 已按本轮校准并登记 M2/M3 代码提交；`VERSION` 与 `package.json` 仍为 1.0.0（首个可安装版本待 M3 完成后编号），发布材料与使用说明/免责声明定稿仍属 T-M4-02。
- **注入脚本构建约定**：本轮已将 `patch/runtime/renderer.js` 拆为入口模板与 `renderer-flags.js`、`renderer-dom.js`；patcher 实现（T-M3-01）须按 `agy-i18n-core.js` 头部说明，先内联替换入口两处标记形成单段 `RENDERER_SCRIPT` 再注入，不可直接注入未展开的 `renderer.js`。
- **源码规模**：`patch/`、`scripts/`、`tests/` 下全部源码 ≤200 行；补丁生命周期集成测试待 CLI 与适配清单落地后补齐（T-M3-03）。
- **临时文件**：`.tmp/m3/inspect.mjs`、`.tmp/m3/unpack.mjs` 为已有会话级取证脚本，已 gitignore；清理前确认非并行会话正在使用。
- **未经明确要求不 commit/push**；文档更新须同步头部版本号与 `CHANGELOG.md [Unreleased]`。

## 4. 验收命令实测记录（2026-12-26）

```text
$ npm run validate
本地化词库校验通过。
  renderer-extra: 197 条（含扫描外补充 2 条）
  main: 270 条
  glossary: 30 个术语，8 条约定
  whitelist: officialCovered 44、keepEnglish 14、excluded 40，候选总数 293

$ npm run check
> npm run validate && npm test
本地化词库校验通过。
  renderer-extra: 197 条（含扫描外补充 2 条）
  main: 270 条
  glossary: 30 个术语，8 条约定
  whitelist: officialCovered 44、keepEnglish 14、excluded 40，候选总数 293
ℹ tests 16
ℹ suites 5
ℹ pass 16
ℹ fail 0
Exit Code: 0

$ node --check <patch/runtime/*.js patch/src/*.mjs scripts/*.mjs>
all syntax ok

$ 注入脚本拆分等价性核对（对照 HEAD:patch/runtime/renderer.js）
old logic lines: 214 new logic lines: 214
sorted logic identical: true lines: 214
```
