# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v1.3 |
| 日期 | 2026-12-26 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md` |

## 1. 当前阶段与上轮停点

- 阶段：M3 补丁器实现进行中；M0/M1/M2 已完成（M2 词条待人工终审）。
- HEAD：`e1bda5a docs: 添加接力执行文档体系与任务清单`（接力执行文档与超行源码拆分已入库）；工作区含本轮未提交改动（CLI 入口与编排模块、`tests/` 骨架与生命周期测试、README/TASKS/STATE/CHANGELOG 与 `package.json` 同步），未经明确要求不 commit/push。
- 已落地的 M3 模块：`patch/cli.mjs`（install/uninstall/status/diagnose）、`patch/src/`（原有基础模块 + inject-build、install、uninstall、inspect）、`patch/runtime/`（agy-i18n-core、renderer 入口与两段子脚本、translator）、`tests/`（4 个测试文件）、`VERSION`（1.0.0）。
- 停点：`manifests/baseline-2.43.1.json` 尚未建立，CLI `install` 默认路径缺基线时以退出码 10 零写入拒绝；仅 `minimal` 模式可用，`full` 模式（主进程菜单/对话框等）尚未实现。

## 2. 下一步

按 `docs/TASKS.md` 第一条未阻塞任务推进：**T-M4-01**（沙箱端到端回归与手工验收）。另 **T-M3-02**（2.43.1 基线清单）受阻，需用户提供真实 2.43.1 原版 `app.asar` 样本或授权在沙箱中提取实测哈希与锚点，不得虚构。每轮开始先实查 `git status`、`git log` 与版本号，再跑验收命令确认基线。

## 3. 已知坑与约束

- **验收基线**：`npm run check` 全绿（6 套件 / 22 用例）；`package.json` 的 `test` 脚本已改为 `node --test "tests/*.test.mjs"`，本机 Node 24 不接受 `node --test tests` 的目录参数。
- **真实安装目录禁写与进程检测**：本机真实 Antigravity 正在运行，CLI 进程检测会正确拦截写入（退出码 11）；全部补丁验证只能在 `.tmp/` 沙箱副本中进行，测试通过 `main(argv, deps)` 注入空进程检测，不增加用户可控绕过开关。
- **词库状态**：`locales/zh-CN/` 四份文件全部通过 `npm run validate`，但条目为 `ai-reviewed`，待人工终审（T-M2-01，受阻）。
- **文档滞后**：`README.md`、`docs/README.md` 与 `CHANGELOG.md [Unreleased]` 已按本轮校准并登记 M2/M3 代码提交；`VERSION` 与 `package.json` 仍为 1.0.0（首个可安装版本待 M3 完成后编号），发布材料与使用说明/免责声明定稿仍属 T-M4-02。
- **注入脚本构建约定**：`patch/runtime/renderer.js` 为入口模板，`patch/src/inject-build.mjs` 已实现内联 `renderer-flags.js`、`renderer-dom.js` 与词库替换，生成单段 `RENDERER_SCRIPT` 并写入 `dist/agy-i18n-core.js`；不可直接注入未展开的 `renderer.js`。
- **源码规模**：`patch/`、`scripts/`、`tests/` 下全部源码 ≤200 行；`tests/cli-lifecycle.test.mjs` 已覆盖安装、幂等、状态/诊断、还原、cleanup-only 与不兼容拒绝（T-M3-03 骨架与生命周期集成完成）。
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
