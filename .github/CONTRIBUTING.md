# 贡献指南（Contributing）

感谢你愿意参与 **antigravity-cn**！本项目是面向 Windows 版 Google Antigravity `2.43.1` 的**非官方**简体中文汉化补丁工具与增量词库，与 Google 无任何关联，未获 Google 认可或授权。

参与前请先阅读：

- [行为准则](CODE_OF_CONDUCT.md)
- [开发规范](../docs/development.md)
- [架构设计](../docs/architecture.md)、[测试说明](../docs/testing.md)、[需求基线](../docs/requirements.md)、[术语表](../docs/glossary.md)

## 1. 可以贡献什么

欢迎以下方向的 Issue 与 PR：

- **补充词库**：`locales/zh-CN/` 的译文纠错、术语统一、缺口词条补充。
- **补丁器与运行时**：`src/`（Rust 工具链）与 `runtime/` 注入脚本的缺陷修复、降级与回滚改进、`tests/` 回归测试补充。
- **文档与 FAQ**：`docs/` 的事实校准、步骤补充、错别字修正。
- **兼容性分析**：新版本 Antigravity 或缺口的分析记录（新版本适配须先开 Issue 讨论，当前仅支持 `2.43.1`）。

以下内容**不接受**：

- 账号破解、绕过授权/鉴权/计费、去限制或任何规避官方机制的功能；
- 收集/上传用户数据、遥测、联网拉取词库或远程脚本；
- 分发 Antigravity 官方程序文件、官方 `zh-CN.json` 词条或未授权语料；
- 与当前任务无关的大范围重构或新增第三方依赖。

## 2. 安全红线（必须遵守）

1. **不触碰真实安装目录与用户数据**：不得修改或提交本机 `%LOCALAPPDATA%\Programs\antigravity` 下的真实文件；验证一律使用 `.tmp/` 沙箱副本，并重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 与 `--user-data-dir`。
2. **唯一补丁面**：仅允许改写 `resources\app.asar`；不修改 `language_server.exe`、`Antigravity.exe`、`app_storage.json` 及用户会话/项目数据。
3. **不提交敏感信息**：不得包含密钥、Token、Cookie、账号、验证码、含私人路径的截图或日志；Issue/PR 中的诊断输出必须脱敏。
4. **保持可逆与离线**：写入遵循「校验 → 备份 → 临时文件 → 校验 → 原子替换」，失败必须回滚；卸载须做 SHA-256 校验后逐字节还原；不得引入联网行为或远程加载词库。
5. **仓库卫生**：临时脚本、取证输出与截图只放 `.tmp/`（已 gitignore），结束前清理；不删除或改写 `antigravity-cn.code-workspace`；不创建 `.github/readme.md`；不提交官方程序文件或官方词条。
6. **非官方声明**：保留「非官方、与 Google 无关」声明，不得暗示获得 Google 认可或授权。

## 3. 开发环境与流程

- **环境**：Windows 10/11 x64；构建需 Rust ≥1.80（使用 Release 二进制则无需 Rust），无 Node.js 运行时依赖；cargo 依赖见 `Cargo.toml`/`Cargo.lock`。验证补丁行为需要本机安装 Antigravity `2.43.1`，但只对副本操作。
- **分支**：Fork 后按 [`docs/development.md`](../docs/development.md) §3.1 创建分支（`feature/*`、`fix/*`、`hotfix/*` 等），一个 PR 聚焦一个问题。
- **门禁**：提交前必须运行：

```bash
cargo test --offline      # 全量门禁（含 agcn validate / check-version / audit-boundaries 与 build-patch 端到端），当前基线 13 个集成测试文件 / 61 用例
agcn build-patch # 合成夹具补丁构建验证（minimal/full）+ 源码分发包与构建报告
```

  仓库已配置 GitHub Actions CI（[`.github/workflows/ci.yml`](workflows/ci.yml)），push/PR 到 `main`/`develop` 会自动运行同一门禁（含版本一致性检查）；本地 `cargo test --offline` 通过同样是合并前提，新增或修复行为必须补充对应测试，失败或跳过的检查不得粉饰为通过。
- **代码规范**（完整见 [`docs/development.md`](../docs/development.md) §5）：
  - Rust（edition 2021，`rust-version = "1.80"`），不随意引入新的第三方依赖；测试可注入写入/进程检测闭包，不增加 CLI 绕过开关；
  - 单源码文件 ≤200 行，超出按职责拆分且不改变公开 API；
  - 关键逻辑写中文注释；被改动文件头部标注路径与版本号（仅更新本次改动文件）；
  - 禁止 `console.log` / `debugger` 留存；错误必须捕获并给出降级或回滚路径；
  - 写入须幂等、原子化，并保留备份与 SHA-256 校验；
  - 命名遵循 `docs/development.md` §2.2，界面元素保留语义化 id。
- **提交信息**：采用 `<type>: <description>`（如 `feat`、`fix`、`docs`、`test`、`chore`、`refactor`、`perf`、`ci`、`revert`），描述 ≤50 字符、小写动词开头、无句号结尾；正文说明变更原因与影响并引用 Issue；保留历史，不默认 squash。

## 4. 词库贡献

词库位于 `locales/zh-CN/`：

| 文件 | 当前规模 | 内容 |
| --- | --- | --- |
| `renderer-extra.json` | 197 条 | 官方词条未覆盖的渲染层硬编码英文→中文 |
| `main.json` | 270 条 | 主进程菜单/对话框/托盘/辅助页面文案 |
| `glossary.json` | 30 术语 + 8 条约定 | 统一译名与翻译约定 |
| `whitelist.json` | 293 候选分类 | 官方已覆盖、保留英文、排除与非译文白名单 |

- 每条词条字段为 `key`、`en`、`zh`、`module`、`location`、`note`、`status`；术语字段为 `en`、`zh`、`keepEnglish`、`note`、`status`。
- **规则**：官方 `/i18n/zh-CN.json` 只读，不得修改或复刻传播；译文非空，除白名单外不得与英文相同；占位符/变量集合须与英文一致；不得破坏 HTML 标签、快捷键文本与转义要求；不得残留整句英文、非法控制字符或纳入用户内容。
- **术语**：先在官方词条与 `docs/glossary.md` 核对；官方无对应时按语境自译并先在术语表登记，禁止同一英文在不同文案中译法不一致。
- **审校状态**：`ai-reviewed`（AI 初译自检，待人工终审）、`reviewed`（人工已审校）、`official`（沿用官方术语）。当前增量词条均为 `ai-reviewed`，人工终审规则见 [`docs/m2-dictionary.md`](../docs/m2-dictionary.md)。
- 修改后必须运行 `agcn validate`；详细校验规则与词条结构见 [`docs/m2-dictionary.md`](../docs/m2-dictionary.md) 与 [`docs/usage.md`](../docs/usage.md) §4。

## 5. 文档贡献

- 文档索引见 [`docs/README.md`](../docs/README.md)；文档不适用 200 行拆分限制，保持完整连贯。
- 每份 `docs/` 文档使用统一头部信息表（路径、版本、日期、状态、关联文档）；实质性修改须递增文档版本，并在 `CHANGELOG.md` 的 `[Unreleased]` 登记。
- 数据与结论必须有实测/官方来源，禁止估算或编造；引用其他文档时使用仓库相对路径。
- 遵守单一事实来源：需求在 `docs/requirements.md`、架构在 `docs/architecture.md`、术语在 `docs/glossary.md`、版本历史在 `CHANGELOG.md`、任务与状态在 `docs/TASKS.md` / `docs/STATE.md`。

## 6. 提交 PR 与评审

- 请使用 [PR 模板](pull_request_template.md)，说明变更摘要、变更类型、验证记录、文档与 `CHANGELOG.md [Unreleased]` 同步情况、风险与回滚方式。
- 提交前自查 [`docs/development.md`](../docs/development.md) §10 评审清单：范围合规、中文注释、无 `console.log`/`debugger`、源码 ≤200 行、词库校验通过、测试通过且未触碰真实安装目录、无临时文件与敏感信息、文档已同步。
- 涉及未拍板事项（范围取舍、技术路线、版本升级、发布）须先在 Issue 讨论，等待维护者明确结论后再实施，不得在 PR 中自行写死。
- 版本保持当前版本（`1.0.4`）；未获维护者确认，不提升版本号或发布 Release。
- 维护者按 [`GOVERNANCE.md`](GOVERNANCE.md) 负责评审与合并，可能要求补充测试、拆分变更或修正文档口径。

## 7. 需要帮助

- 使用与排障：见 [`SUPPORT.md`](SUPPORT.md)、[FAQ](../docs/faq.md)、[使用说明](../docs/usage.md)、[安装与部署指南](../docs/install-deploy.md)。
- 安全漏洞：**请勿公开提交 Issue/PR**，按 [`SECURITY.md`](SECURITY.md) 私密报告。
