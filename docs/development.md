# 开发规范

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/development.md` |
| 版本 | v2.5 |
| 日期 | 2027-01-01 |
| 状态 | 现行（v2.0.3 发布轮更新语言与工具链细则；CI 循环验证轮补充 `scripts/` 与 `.githooks/` 约定） |
| 关联文档 | `docs/architecture.md`、`docs/testing.md`、`docs/glossary.md`、`docs/README.md` |

## 1. 基本原则

1. **用户明确指示 > 项目文档/规则 > 通用默认**；冲突时按此顺序取舍。
2. **文档先行、事实为准**：数据、路径、哈希、词条数必须来自实测或官方词条，不得估算或编造；引用实测结果须注明来源文档或命令输出。
3. **可逆与安全优先**：任何改动都必须可还原、可降级；不破坏登录、会话、网络与自动更新；不引入数据收集与外部请求。
4. **最小改动**：补丁面仅限 `resources/app.asar`；不修改 `language_server.exe` 与 `Antigravity.exe`；不触碰用户数据。
5. **文档与代码同步**：实现变化当次更新对应文档与 `CHANGELOG.md`，不留漂移。

## 2. 仓库结构与命名

### 2.1 目录约定

当前仓库已落地 `src/`（Rust）、`runtime/`、`locales/`、`manifests/`、`tests/`、`landing/` 与 `docs/`：

```text
src/         # 补丁工具与工具子命令源码（Rust 单一二进制 agcn + 库 antigravity_cn：CLI、检测、备份、安装、还原、重打、诊断、词库校验、审计、审校、构建验证）
runtime/     # 注入到应用的运行时脚本（渲染层字典、主进程菜单/壳层、翻译核心；include_str! 编译期内嵌）
locales/     # 补充词库、术语表与校验配置（zh-CN/；编译期内嵌）
manifests/   # 应用版本适配基线（编译期内嵌，可用 --baseline 覆盖）
tests/       # Rust 集成测试（15 个文件 / 73 用例）与公共/合成夹具
landing/     # Vercel 静态落地页（index.html / styles.css / app.js）
scripts/     # 工程脚本（CI 循环验证：ci-loop.mjs、ci-loop/*.mjs 与 ci-loop.config.json；仅 Node 原生 API，零 npm 依赖）
.githooks/   # git 钩子（post-commit 触发 CI 循环；启用：git config core.hooksPath .githooks）
docs/        # 项目文档（唯一文档目录，索引 docs/README.md）
dist/        # 构建产物（源码分发 zip、build-report.json、发布 exe，已 gitignore）
reports/     # 本地报告（reports/ci-loop/，已 gitignore，不入库）
.tmp/        # 会话级临时文件（已 gitignore，不入库，任务结束清理）
```

- 仓库根目录只保留：文档（`README.md`、`CHANGELOG.md`、`PROMPT.md`）、清单（`VERSION`、`Cargo.toml`、`Cargo.lock`、`LICENSE`）、必需配置（`.gitignore`、`antigravity-cn.code-workspace`、`vercel.json`）。
- 禁止在仓库根目录创建临时脚本、输出文件、截图或审计 JSON。

### 2.2 命名规范

| 类型 | 规范 | 示例 |
| --- | --- | --- |
| 源码文件 | Rust（edition 2021），模块名 snake_case，扩展 `.rs`（单文件超 200 行按职责拆分） | `inject_build.rs`、`process_check.rs` |
| 运行时脚本（`runtime/`） | JavaScript，kebab-case，扩展 `.js`（注入到 Electron 应用内执行） | `renderer-dom.js`、`main-shell.js` |
| 结构体/枚举 | PascalCase | `ParsedAsar`、`ManifestState`、`ExitCode` |
| 函数/变量 | snake_case | `build_patched_asar`、`run_install` |
| 常量/配置键 | SCREAMING_SNAKE_CASE | `EMBEDDED_BASELINE`、`DEFAULT_INSTALL_DIR` |
| 测试文件 | `tests/<主题>.rs`（集成测试）或文件内 `#[cfg(test)]` | `tests/cli_lifecycle.rs`、`tests/runtime_contract.rs` |
| CSS/选择器 id | kebab-case，语义化 | `appearance-language`；禁止 `div1`/`box` |
| 词库键 | 模块.语义路径，camelCase 段 | `menu.newWindow`、`dialog.quit.title`、`tray.agent.running` |

- 被改动的源码/脚本文件头部标注路径与版本号（Rust 如 `// src/install.rs v2.0.1`，运行时脚本如 `// runtime/main-menu.js v2.0.0`），**仅更新本次实际改动的文件**，禁止全仓库批量刷写。
- 关键逻辑必须添加中文注释（说明目的、约束与降级行为）。

## 3. 分支与提交规范

### 3.1 分支管理

| 分支 | 用途 |
| --- | --- |
| `main` | 稳定分支（当前默认分支） |
| `develop` | 集成分支（需要时启用） |
| `feature/*` | 新功能开发 |
| `fix/*`、`bugfix/*` | 缺陷修复 |
| `hotfix/*` | 紧急修复 |
| `release/*` | 发布准备 |

### 3.2 提交信息格式

```text
<type>: <description>

[可选正文]

[可选页脚]
```

| 类型 | 用途 | 类型 | 用途 |
| --- | --- | --- | --- |
| `feat` | 新增功能 | `test` | 测试相关 |
| `fix` | 修复缺陷 | `chore` | 构建/依赖/配置 |
| `docs` | 文档更新 | `perf` | 性能优化 |
| `style` | 代码风格 | `ci` | CI/CD 配置 |
| `refactor` | 代码重构 | `revert` | 回滚 |

- 描述简短明了（≤50 字符），首字母小写、动词开头、无句号结尾；正文每行 ≤72 字符。
- 正文说明变更内容、原因与影响；页脚引用 issue/PR（`Closes #123`）、标注破坏性变更（`BREAKING CHANGE:`）。
- 涉及版本号变更时，在正文或页脚标注新版本号（如 `chore: 同步文档并更新版本至 v0.2.0`）。
- 历史提交保留，不默认 squash 合并，便于回滚。

示例：

```text
feat: 添加 zhs 语言包启用注入层

- 在 preload 主世界包装 WebSocket，仅对 GetMendelFlags 数据帧补入 enable-i18n
- 异常时静默降级，不阻塞启动
- 不开启 devMode 与 enable-developer-mode

Refs: FR-01
```

## 4. 版本管理与变更记录

- 项目当前版本 `2.0.5`（版本历史见 `CHANGELOG.md` 与 GitHub Releases）。
- **文档改动**：每次实质性修改递增对应文档头部版本号，并在 `CHANGELOG.md [Unreleased]` 的 `Added/Changed/Fixed` 等小节登记；纯文档变更不单独发布版本。
- **代码/交付物改动**（M3 建立版本源后）：每次修改至少递增一次最小版本号（patch）；新增向后兼容功能升 minor；破坏性变更升 major。版本号须同步全部单一来源位置（如 `Cargo.toml` 的 `version`、`Cargo.lock`、`VERSION`、README/发布说明中的版本标注、页脚展示位、`CHANGELOG.md` 新版本小节；未涉及展示位不更新）。
- 组件/应用若含版本展示，按项目约定格式 `V<语义版本>· build <10位 yymmddhhmm>` 置于页脚唯一展示位，版本取自单一来源，不得硬编码。
- 历史 `CHANGELOG.md` 已发布条目不可篡改；变更记录使用 `[Unreleased]` 累积。

## 5. 编码规范

- **语言与工具链**：Rust（edition 2021，`rust-version = "1.80"`），单一二进制 `agcn` + 库 `antigravity_cn`；依赖仅 `serde`、`serde_json`（`preserve_order`）、`sha2`、`regex`、`flate2`（`rust_backend`），新增依赖须评估许可与体积并更新 `THIRD-PARTY` 说明；禁止 `unsafe`（如确需须在评审中说明安全性）。错误统一以 `PatchError`/`ExitCode` 返回，不 panic 处理用户可触发路径；门禁为 `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（15 个集成测试文件 / 73 用例，含 `agcn validate`/`check-version`/`audit-boundaries`/`build-patch` 端到端）与 `cargo run --offline -- build-patch`（合成夹具补丁构建校验 + 源码分发打包，产物写入 `dist/`）；GitHub Actions CI（`.github/workflows/ci.yml`）在推送/PR 到 `main`/`develop` 时以 `windows-latest` / Rust stable 执行门禁、构建并上传产物，`.github/workflows/release.yml` 在 `push tag v*` 时自动打包发布（源码 zip、构建报告与 `agcn-v<版本>-windows-x64.exe`）。
- **文件规模**：源代码单文件超过 200 行必须按职责拆分（CLI/编排/纯函数/类型/常量分离），拆分不改变公开 API；单个函数超过 20 行考虑拆分。
- **禁止**：`dbg!`、`println!` 调试输出留存于提交代码；生产日志统一走 `src/logger.rs` 并脱敏。
- **`expect()` 口径**：源码中只允许两类 `expect()`——编译期常量表达式（如常量正则、内嵌字符串）与测试夹具/公共测试辅助代码；每处须在同行或上一行注释说明「恒成立」的理由（现存的 17 处集中在常量正则、内嵌词库字符串与 `src/fixtures.rs` 合成夹具三类，均属允许范围）。`unwrap()` 一律禁止。match 兜底不得用 `panic!`/`unreachable!()` 表达「不可达」，须返回 `PatchError`（`ExitCode::Usage` 或更合适的退出码），并补守门用例（如 `tests/cli_hardening.rs` 的未知命令/缺参用例）。
- **错误处理**：注入与补丁逻辑必须全量捕获异常并定义降级路径（见 `docs/architecture.md` §6）；不吞掉补丁器关键错误——写操作失败必须回滚并以明确退出码返回（`ExitCode` 0/1/2/10/11/12/13/14）。
- **安全**：用户输入必须校验；文件路径规范化后再拼接，防止路径穿越；不将用户可控字符串拼接进命令执行。
- **国际化**：界面与提示文案统一从词库/翻译文件读取，不在逻辑中散落硬编码中文或英文；补丁工具面向中文用户输出，词库键位与英文原文保持一一对应，便于校验与增量维护。
- **可访问性**：界面/模板变更保持语义化 HTML、ARIA 属性与键盘可达性；中文界面 `document.documentElement.lang` 为 `zh-CN`。
- **幂等与原子性**：补丁写入遵循「临时文件 → 校验 → 原子重命名」；重复执行不得累加修改或破坏备份。
- **注释与文档**：关键逻辑写中文注释；不写无意义注释；模块对外行为在文档或类型中说明。

## 6. 词库与文案规范

1. 官方 `/i18n/zh-CN.json` **只读**：不修改、不打包、不分发；补充词库独立维护。
2. 每条词条包含：键、英文原文、中文译文、模块/位置、审校状态；覆盖官方译文时必须在备注写明原因。
3. 译文不得为空；除白名单（品牌名、快捷键、专有名词等）外，译文不得与英文相同。
4. 占位符/变量集合必须与英文一致（支持 `{name}`、`{count}`、`$1`、`$NAME$` 等既有形式，按所在层规则处理）；不得破坏 HTML 标签、快捷键文本与 `escapeLt` 等转义要求。
5. 术语必须在官方 `zh-CN.json` 检索并沿用；无对应时按 `docs/glossary.md` 自译并登记本表，禁止同一英文在不同文案中翻译不一致。
6. 不得引入非法控制字符或整句残留英文；不得把用户内容（会话、文件名、路径）纳入替换范围。
7. 词库变更必须通过校验脚本（M2/M3 落地，规则见 `docs/testing.md` §6.1）。

## 7. 文档规范

- 每份文档使用统一头部信息表：文档路径、版本、日期、状态、关联文档（按需补充基线版本/读者）。
- 文档正文使用中文；路径、键名、函数名、命令与原文英文保持原样。
- 文档间引用使用仓库相对路径（如 `docs/foo.md`），不写失效锚点。
- 状态必须如实标注：「定稿 / 已完成（PoC 证据）/ 现行 / 规划口径 / 待定」；未实现能力不得描述为已实现。
- 单一事实来源（见 `docs/README.md` §4）：不在多处重复维护需求、版本历史、任务清单、术语口径。
- 文档不拆分为碎片（`.md` 不受 200 行源码拆分规则限制），保持完整性与连贯性。
- 每次修改同步递增文档头部版本，并在 `CHANGELOG.md [Unreleased]` 登记。

## 8. 安全与合规红线

- 不提交任何密钥、Token、Cookie、账号或私人路径截图；日志/诊断输出须脱敏。
- 不绕过、不修改账号登录、鉴权、网络请求、遥测逻辑；不提供破解/去限制功能。
- 不修改 `language_server.exe`、`Antigravity.exe` 二进制；不注入远程脚本；运行时禁止远程加载词库。
- 注入逻辑仅处理本机回环 `127.0.0.1` 的 `GetMendelFlags` 帧，不发起外部网络请求、不收集数据。
- 备份与还原必须做 SHA-256 校验；还原保护规则（仅当前哈希等于 `patchedSha256` 才还原）不可弱化。
- 不随项目分发官方词条或 Antigravity 原始文件；不得将用户本机应用文件提交进仓库。
- 测试与 PoC 一律使用沙箱副本，禁止改动真实安装目录与用户数据。
- 文档与发布页保留「非官方、与 Google 无关」免责声明；合规口径见 `docs/requirements.md` NFR。

## 9. 临时文件与产物卫生

1. 会话级临时脚本、取证输出、截图、中间 JSON 一律放 `.tmp/`，禁止写入仓库根目录。
2. `.gitignore` 保持包含 `.tmp/`；词库与测试产物忽略 `.tmp/**`（门禁 `cargo test --offline` 已落地）。
3. 临时文件不入库；任务完成后清理本轮创建的临时文件；若需长期保留证据，摘要写入 `docs/` 或转化为测试断言。
4. 长期产物（报告、覆盖度、构建输出）写入约定产物目录并预先 gitignore，不散落根目录。
5. 不删除或清理 `.code-workspace` 等必需配置文件；不创建 `.github/readme.md`。

## 10. PR 与评审清单

PR 描述须包含：变更总结、动机/关联需求编号（FR/NFR）、测试或验证方式（命令与结果）、文档与 CHANGELOG 同步情况、风险与回滚方式。

评审检查清单：

- [ ] 变更范围符合需求与架构边界，未扩大补丁面或触碰红线
- [ ] 关键逻辑有中文注释，无 `dbg!` / `println!` 调试输出
- [ ] `cargo fmt`、`cargo clippy -- -D warnings`、`cargo test --offline` 通过
- [ ] 源代码文件 ≤200 行（超出已拆分），命名符合规范
- [ ] 词库条目通过校验：键唯一、占位符一致、术语统一、覆盖原因已记录
- [ ] 新增/修改测试通过，沙箱验证未触碰真实安装目录（如适用）
- [ ] 文档（含头部版本号、交叉链接）与 `CHANGELOG.md [Unreleased]` 已更新
- [ ] 无临时文件、敏感信息、密钥或本机应用文件被提交
- [ ] 如属未拍板事项，已回到需求方确认并在文档中登记结论

## 11. 协作与验证约定

- 子代理/搜索/静态推断的结论视为待验证线索，必须以实际工具输出（脚本、编译、测试、哈希）复核后才能写入文档或结论。
- 编辑同一文件的多处内容须串行执行并落盘复核，避免并行编辑相互覆盖。
- 外部模型/远程请求失败后等待 30 秒再重试，不立即反复重试。
- 开始工作前先检查仓库实际状态（`git status`、`git log`、现有文档），不依赖过时会话记忆；未经明确要求不擅自 commit/push。
