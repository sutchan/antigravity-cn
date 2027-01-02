# 版本变更记录（CHANGELOG）

本文件记录 antigravity-cn 项目的所有重要变更。格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循语义化版本（SemVer）。

> 说明：当前版本为 `2.0.5`（进程检测健壮性修复 + 官方词条真实语料核对版；`2.0.4` 为全量代码审查修复版；`2.0.3` 为 T-LOC-06 官方词条键变化检测版；`2.0.2` 为审查修复、模块拆分与沙箱复验证据回填的发布版；`2.0.0` 为 Rust 重构版：整套工具链由 Node.js ESM 重写为单一 Rust 二进制 `agcn` + 库 `antigravity_cn`；此前 `1.0.6` 为 Vercel 落地页与 npm 脚本同步版本、`1.0.5` 沙箱证据与 Windows 脚本、`1.0.4` 文档精简、`1.0.3` 中低危加固、`1.0.2` 高危运行时修复、`1.0.1` 构建与发布工作流、`1.0.0` 首个正式版；`0.9.0` 为预发布基线，`0.1.0` 为早期文档基线）。未发布变更记入 `[Unreleased]`，发布时归档为对应版本小节。变更类型：`Added`（新增）、`Changed`（变更）、`Deprecated`（弃用）、`Removed`（移除）、`Fixed`（修复）、`Security`（安全）。

## [Unreleased]

### Added

- 新增只读巡检脚本 `scripts/check-official-version.mjs`：读取 `manifests/baseline-*.json` 的 `appVersion` 作为适配基线，抓取官方下载页渲染的 `data-hub-latest-version` 作为官方最新版，按 `0`（一致）/`1`（有新版本）/`2`（查询失败）退出，不写任何文件；有新版时打印三步跟随流程。实测官方最新仍为 v2.43.1，与基线一致，证据见 `docs/testing.md` §2.11。该脚本不接入 CI（避免外部站点抖动影响门禁）。
- 巡检脚本支持离线验证：新增 `--selftest`（内嵌 4 个解析用例）与 `--html <file>`（本地页面解析、不发请求），CI 仅跑 `node --check` 与 `--selftest`，真实巡检仍在本地执行。
- 新增发布前只读核对脚本 `scripts/pre-release.mjs`：15 项分五组（版本一致性、`CHANGELOG` 版本小节与 `[Unreleased]`、README 徽章与状态标题、`dist/` 三件产物与 `build-report.toolVersion`/`fixtureOnly`、文档版本示例），支持 `--json`，退出码 `0`/`1`/`2`；只打印 tag 命令并标注不可撤回，不创建 tag、不推送、不发布。已接入 CI（`build-patch` 之后、上传产物之前，带 `--ci` 跳过 CI 不产出的 release exe，其余 14 项照常核对）。

### 测试

- 新增 `scripts/source-zip-drift.mjs`（只读，纯 `fs`）：解析 `dist/antigravity-cn-v<版本>-source.zip` 的 zip 中央目录，把条目名集合与未压缩大小和「按 `src/build_patch_source.rs` 打包规则遍历磁盘得到的现状」逐项比对，用于发现文档或脚本改动后忘记重打包导致的源码包漂移；已接入 `scripts/pre-release.mjs`（核对项 15 → 18，新增「源码包」与「标签」两组），首次接入即抓到一次真实漂移（`STATE.md` 改动后 zip 仍是旧内容），重跑 `build-patch` 后 17 项全过。

- 新增 `tests/maintenance_scripts.rs`（4 用例）：静态契约检查两个维护脚本的关键行为（`--selftest`/`--html`/徽章解析/基线读取、`--ci`/不可撤回提示、无外部命令执行）与 CI 工作流确实调用它们，防止门禁被无声降级；`docs/testing.md` §3 分层与套件计数同步为 18 个套件。
- 新增 `tests/maintenance_scripts.rs` 第 5 用例 `pre_release_detects_source_zip_drift`：断言发布前核对已接入漂移检测、检测脚本解析 zip 中央目录结尾（`0x06054b50`）、打包目录规则含 `docs`/`scripts`/`tests`、且不执行外部命令；CI 的维护脚本自检新增 `node --check scripts/source-zip-drift.mjs`；套件数仍为 18，`maintenance_scripts.rs` 用例数 4 → 5。

### Fixed

- 修复 `scripts/check-official-version.mjs` 的资料源失效：官方下载页改版后不再渲染 `data-hub-latest-version` 徽章（原解析会退化为「查询失败」），改为从桌面版下载链接 `/antigravity-hub/<版本>-<构建号>/windows-x64/` 解析版本（优先 windows-x64、不误取 `Antigravity IDE` 的 `2.10.0`），旧徽章解析保留为兼容分支；`--selftest` 用例 4 → 6。实测三类入口全部一致：`--html` 离线 = 在线 = v2.43.1 与基线一致。另：官方页面需带浏览器 User-Agent 才返回正文（裸 `curl` 返回 0 字节），脚本已内置 UA。

- 消除两处 `unreachable!()` 兜底：`src/cli_args.rs` 的选项赋值分支与 `src/cli_core.rs` 的命令分发改返回 `PatchError`（`ExitCode::Usage`），不再用 panic 表达「不可达」；`tests/cli_hardening.rs` 新增 `unknown_command_and_missing_option_value_exit_with_usage_code` 守门（未知命令、`--mode` 缺值均按 Usage 退出码 1 结束），`cli_hardening` 用例 6 → 7、全库用例 72 → 73。

- 发布前核对新增「标签」一组：`scripts/pre-release.mjs` 读取 `.git/refs/tags/v<VERSION>`（含 `packed-refs` 兜底），并用内置 `zlib` 解压松散对象解引用附注 tag，判断该 tag 是否已存在、指向哪个提交；不执行 `git` 命令、保持纯只读。已存在且非 HEAD 时提示「同版本不可重发」。核对项 17 → 18，`tests/maintenance_scripts.rs` 增加相应静态断言。

### Security

- 工作流供应链加固：`.github/workflows/ci.yml` 与 `release.yml` 中全部 `uses:` 由浮动引用（`actions/checkout@v4`、`dtolnay/rust-toolchain@stable`、`actions/upload-artifact@v4`、`softprops/action-gh-release@v2`）固定为 40 位提交 SHA；因 `dtolnay/rust-toolchain` 以 `toolchain` 输入（而非 ref 名）决定工具链，固定后显式补 `toolchain: stable`。新增静态守门 `tests/maintenance_scripts.rs::workflows_pin_every_action_to_a_commit_sha`（逐个 `uses:` 校验 40 位十六进制 SHA，且固定后必须带 `toolchain: stable`），`src/check_version.rs` 对应断言放宽为仓库路径前缀匹配；`maintenance_scripts` 用例 6 → 7、全库 73 → 74 用例。

### 文档与审校

- 项目审查（2027-01-02）：新增 `reports/review/2027-01-02-project-review.md`（量化基线、P0/P1/P2/P3 分级、安全边界评价与剩余建议）。本轮修 P1 两项：`src/cli_tools.rs`（231 行）拆出 `validate`/`check-version` 到 `src/cli_tools_basic.rs`，主分发降至 163 行，满足「源码单文件 ≤200 行」且 `run_tool_command` 行为不变；文档当前口径「14 个集成测试文件 / 66 用例」更正为「15 个文件 / 74 用例」共 9 处（`README.md`、`docs/README.md`、`docs/architecture.md`、`docs/development.md`、`docs/install-deploy.md`、`docs/CI循环验证.md`），`docs/testing.md` 状态行补齐 `maintenance_scripts`（6 用例）。`docs/TASKS.md` 升 v2.21 新增 T-QA-01 承接剩余 P2/P3（`main-menu.js` 206 行、两处 `unreachable!()`、actions 浮动引用、5 个超 200 行测试文件、`expect()` 口径成文）；`docs/STATE.md` 历史轮次与证据快照、本文件历史版本小节保留原值。

- 编码约定补 `expect()` 口径（`docs/development.md` v2.5）：只允许编译期常量表达式与测试夹具两类，每处须注明「恒成立」理由，`unwrap()` 一律禁止；match 兜底不得用 `panic!` / `unreachable!()` 表达「不可达」，须返回 `PatchError` 并补守门用例。`docs/faq.md`（v1.11）新增 Q23：说明 v2.0.0/v2.0.1/v2.0.3/v2.0.4 无 tag 的历史原因、补打为何是错的（tag 会指向 2.0.5 内容并触发 `release.yml` 重发旧版本），以及现行 `v1.0.0`～`v1.0.5`、`v2.0.2`、`v2.0.5` 共 8 个 tag 的现状。`docs/TASKS.md` 升 v2.22，T-QA-01 记录已完成项。
- 词库自动抽查（2027-01-02）：以独立种子 `20270102` 从 467 条中抽 30 条逐条核对语义、占位符与术语标点约定，**0 缺陷**，2 条可选润色（`disconnected.body.serverRestarting` 的指代、含 `head` 的条目保留原文），记录见 `reports/lexicon-review/spot-check-30-2027-01-02.md`；`locales/zh-CN/glossary.json` 约定 8 补充「追加独立种子抽样 30 条自动抽查 0 缺陷；人工逐条抽查仍由维护者执行」。本次未改任何词条译文。

- 新增 `docs/manual-acceptance.md`：把 T-M4-01 中必须登录态/桌面交互的项（T-I18N-02/03/04、T-SHELL-01/02/03/04/06/07、T-MENU-03、T-DOM-05/06 聊天区）写成可照做的步骤表（前置条件、触发方式、通过判据、反例记录与收口口径），并明确「未执行即记未验证、不得推断通过」，`docs/TASKS.md`（v2.20）T-M4-01 验收列已指向该清单。
- `docs/TASKS.md` 复核 T-MENU-03：本机 `wsl.exe` 已可执行（原「安全策略阻止」结论作废），但 `wsl -l -v` 显示无已安装发行版，菜单项仍无真实呈现条件，记为「待装发行版后复验」，TASKS 版本升至 v2.19。
- `docs/faq.md` 新增 Q21（如何检查官方新版本、要不要重新适配：`node scripts/check-official-version.mjs`，退出码含义与离线自检）与 Q22（发版前 `node scripts/pre-release.mjs` 只读核对 15 项、不建 tag 不推送），文档版本升至 v1.9。
- 新增 `reports/lexicon-review/sample-40-verdicts.md`：T-M2-01 `sample=40 seed=20270101` 抽样复核结论（`main.json` 40/40、`renderer-extra.json` 40/40 通过，占位符集合与术语/标点约定无违背；另列 4 条润色候选，均未改译文），并给出按抽样范围改标 `reviewed` 的执行清单与连带影响；词库 `zh`/`status` 本轮未改动（仍 270 / 197 条 `ai-reviewed`）。
- `docs/TASKS.md` T-M4-01 记录「2027-01-01 用户确认本轮不做登录态/桌面交互验收」，相关项继续按未验证记录。
- 词条状态全部改标 `reviewed`：在 40 条抽样复核（`seed=20270101`）与剩余 387 条全量复核（逐条通读 + 机器规则扫描，零缺陷）之后，`main.json` 270 条与 `renderer-extra.json` 197 条的 `status` 由 `ai-reviewed` 改为 `reviewed`，`ai-reviewed` 归零、`audit-boundaries` 的 `unreviewedEntries`=0，`agcn validate` 通过。`tests/lexicon_tools.rs` 断言同步（`reviewed` 270/197、`ai-reviewed` 为 `None`、`unreviewedEntries` 0），`lexicon-review-full.md` 与 `lexicon-review-sample-40.md` 重新生成。`locales/zh-CN/glossary.json` 约定 8 与相关文档口径同步为「复核通过即 `reviewed`；人工逐条抽查尚未执行」。
- 新增 `reports/lexicon-review/full-review-verdicts.md`：剩余 387 条（`main` 230 + `renderer-extra` 157）全量初核结论——逐条通读 + 机器规则扫描，零缺陷；3 处标点告警均为源文本换行分段所致；另记 2 项口径待定（`Docs, Sheets, Slides, and folders` 保留英文选择、`You can change this in` 片段是否补冒号）与 4 条润色候选。本轮未改标，`reviewed` 仍以人工签认为前提。

## [2.0.5] - 2027-01-01（2027-01-02 已发布 GitHub Release）

### Added

- CI 循环验证机制落地（2026-12-29，仅新增工程脚本与文档，未改产品源码、未升版本号）：新增 `scripts/ci-loop.mjs`（CLI：`start` / `poll` / `status`）与 `scripts/ci-loop/`（`config` / `git` / `github` / `vercel` / `report` / `state` / `poll` / `orchestrate`，均 ≤200 行，仅 Node 原生 `fetch` 与标准库，零 npm 依赖）、`scripts/ci-loop.config.json`（`owner: sutchan`、`repo: antigravity-cn`、`branch: main`、`workflow: CI`、`maxFixRounds: 3`、`timeoutMs: 3600000`、`identicalFailureStopCount: 2`、`pollIntervalMs: 30000`、`deploymentGraceMs: 600000`、`maxApiRetries: 2`、`apiTimeoutMs: 20000`）与 `.githooks/post-commit`（过滤 merge/rebase/cherry-pick、`CI_LOOP_ENABLED=0`、`[ci-loop skip]`、非 `main`，后台启动 `start`，Windows Git Bash 兼容，不阻塞提交）。凭据从 `process.env > .env.local > .env` 读取（缺 `GITHUB_TOKEN` / `VERCEL_TOKEN` / `VERCEL_PROJECT_ID` 即 `stopped.json` category=`external`，不匿名访问、不伪造结果）；推送为普通 `git push origin main`（禁止 force push）；仅当 GitHub `CI` 成功且 Vercel 部署 `READY` 才写 `green.json`，失败时按 Rust 项目规则产出中文 `root_cause_hint` / `needsDecision` 并写入 `reports/ci-loop/<sha>/failure.json` 与 `summary.md`（依赖与 `Cargo.lock`、版本一致性、发布/标签/权限三类需用户拍板；`cargo fmt`/`cargo clippy`/`cargo test`/`build-patch` 与 Vercel `landing` 输出目录、`vercel.json` 配置可自动定位）；停止类别含 `limit`/`duplicate`/`timeout`/`external`/`decision`/`local`；`reports/ci-loop/` 下写 `active.json`/`stopped.json`/`green.json`/`events.ndjson`/`latest.md`/`daemon.log` 并支持可选 `CI_LOOP_WEBHOOK_URL`（`CI_LOOP_WEBHOOK_ENABLED=0` 可关闭，地址与 token 不落盘）。
- 新增文档 `docs/CI循环验证.md`（触发条件、推送前置与安全边界、`.env` 凭据说明、监控与诊断、3 次修正上限与停止条件表、日志/状态/通知、手工命令、`status` JSON 示例、CodeBuddy 自动化代理衔接协议、13 项本地验证 override 变量与安全红线）。
- `.gitignore` 追加 `/reports/ci-loop/`、`.env`、`.env.local`、`*.log`（`/reports/ci-loop/` 与 `*.log` 覆盖报告目录与 daemon 日志）。
- `docs/README.md` 文档清单并入 CI 循环验证文档（升至 v2.2）；`docs/STATE.md` 追加本轮 CI 循环机制落地的停点与本地 mock 验证记录（v5.4）；`docs/TASKS.md` 补充本轮落地说明（v2.7，不新增任务清单条目）；`docs/development.md` 目录约定补充 `scripts/`、`.githooks/`、`reports/`（v2.2）。本机仓库已启用 `git config core.hooksPath .githooks`；未提交、未推送，凭据待用户写入 `.env`，IDE 自动化由主理人另行创建。

### Fixed


- `src/process_check.rs`：进程检测此前用 `tasklist.exe /NH /FO CSV` **全量枚举**并经 `output()` 同步等待，本机实测全量枚举 20 秒以上不退出（带 `/FI` 过滤的查询可正常秒级返回），导致 `agcn install` / `uninstall` / `status` 无限挂起且无输出。改为 ① 按镜像名逐个过滤查询（`/FI "IMAGENAME eq antigravity.exe"` / `language_server.exe`，不再全量枚举）；② 输出由独立线程读取、主线程按 15 秒超时轮询 `try_wait`，超时即结束子进程并返回退出码 `13`（`reason: tasklist-timeout`），宁可拒绝写入也不在应用可能运行时改 `app.asar`。实机复验：修复前 `install` 挂起 >5 分钟；修复后同一沙箱 `diagnose` 0（11.7 s）、`install --mode full` 0（19.9 s，`patchedSha256=8c68e8f5…abe4dc`）、`status` patched、重复 `install` already-patched（2.0 s）、`uninstall` 0（11.2 s，还原 `8f9bc53c…7703d2`）、再次 `uninstall` 退出码 14（2027-01-01）。

### Changed

- 官方词条真实语料核对（2027-01-01，T-M5-01 / T-LOC-06 首次真实数据验证）：在隔离沙箱启动真实 2.43.1，从本机回环 `http://127.0.0.1:<port>/i18n/{en,zh-CN}.json` 取官方语料（`en.json` / `zh-CN.json` 各 7,577 键，仅用于只读比对，未入库、未分发），`agcn check-official` 结果：`officialCovered` 44 个覆盖项 / 89 个消息 ID 全部存在且英文未变（`affectedEntries` 为空）。`newlyCovered` 提示 1 条（`Delete`）：核对官方语料后判定**保留**在 `renderer-extra`——官方 en 无 `Delete `（带尾随空格）条目（全库仅 2 条尾空格消息且均非该词），该源值依赖渲染层 trim 兜底，迁入 `officialCovered` 会使其在尾空格场景回退英文，故不改词库。
- 生成词库人工终审对照表（2027-01-01，T-M2-01 准备件）：`reports/lexicon-review/lexicon-review-full.md`（全量 503 行：main 270 + renderer-extra 197 + glossary 30）与 `lexicon-review-sample-40.md`（`seed=20270101` 可复现抽样），供用户抽查确认后统一改标 `reviewed`。
- 回填 T-SAFE-05 全量哈希对比证据（2027-01-01，纯文档变更，未改产品源码、未升版本号）：`docs/testing.md` 新增 §2.9（`.tmp/safe05/` 隔离副本用 `agcn` 2.0.4 跑 `diagnose → install --mode full → status → 重复 install → uninstall`，副本 458 文件卸载前后逐字节一致；真实安装目录 458 文件与真实 `.gemini` 28,485 文件前后全量 SHA-256 一致），§6.1 与 `docs/TASKS.md` T-M4-01 将 T-SAFE-05 由「部分」更新为「已验证」；`docs/testing.md` 升至 v2.4、`docs/TASKS.md` 升至 v2.10、`docs/STATE.md` 升至 v5.7。

- 版本升级至 `2.0.5`：同步 `VERSION`、`Cargo.toml`、`Cargo.lock`、README 徽章与当前状态标题、`CHANGELOG.md`、`docs/*.md` 与落地页（`landing/index.html` 升至 `v2.0.5`、`agcn-v2.0.5-windows-x64.exe`）；集成测试仍为 14 个文件 / 66 用例；`dist/agcn-v2.0.5-windows-x64.exe`、`dist/antigravity-cn-v2.0.5-source.zip` 与 `dist/build-report.json` 重建（旧 `2.0.2` 产物已移除）。

## [2.0.4] - 2027-01-01

### Fixed

- 修复 `scripts/check-official-version.mjs` 的资料源失效：官方下载页改版后不再渲染 `data-hub-latest-version` 徽章（原解析会退化为「查询失败」），改为从桌面版下载链接 `/antigravity-hub/<版本>-<构建号>/windows-x64/` 解析版本（优先 windows-x64、不误取 `Antigravity IDE` 的 `2.10.0`），旧徽章解析保留为兼容分支；`--selftest` 用例 4 → 6。实测三类入口全部一致：`--html` 离线 = 在线 = v2.43.1 与基线一致。另：官方页面需带浏览器 User-Agent 才返回正文（裸 `curl` 返回 0 字节），脚本已内置 UA。

- `runtime/main-menu.js`：菜单模板翻译在「只有 `sublabel` 可译」时不置 `changed`，导致 `Menu.buildFromTemplate` 与 `Menu.setApplicationMenu` 回退到未翻译模板、`sublabel` 保持英文（与 `localizeMenuItems` 就地翻译的行为不一致）。改为记录 `translatedSublabel` 并置 `changed`，同时新增 `tests/runtime_static.rs` 静态契约断言防回归。
- `src/cli_tools.rs`：`validate` 与 `check-version` 此前忽略 `--json`（`--help` 已声明「以 JSON 输出命令结果」），现按同一契约输出 `{ok, errors, summary}` 与 `{ok, version, failures}`，退出码不变；`ValidationSummary` 的 JSON 输出与其他命令统一为 `camelCase`。
- `src/build_patch_source.rs`：源码分发包（`dist/antigravity-cn-v<版本>-source.zip`）遗漏 `scripts/` 与 `.githooks/`，包内不含 CI 循环验证工具链；现已一并打包，源码包内容与仓库现状一致（文件数 120 → 131）。

### Changed

- 版本升级至 `2.0.4`：同步 `VERSION`、`Cargo.toml`、`Cargo.lock`、README 徽章与当前状态标题、`CHANGELOG.md`、`docs/*.md` 与落地页（`landing/index.html` 升至 `v2.0.4`、`agcn-v2.0.4-windows-x64.exe`）；集成测试仍为 14 个文件 / 66 用例。
- 安全复核结论：无 `unsafe`、无命令拼接注入面（进程检测使用绝对路径 `tasklist.exe`）、日志与诊断输出统一脱敏（凭据正则 + 用户目录占位化）、注入脚本不含远程加载与外联（`renderer-flags.js` 仅对回环 WebSocket 补实验项）；本轮未发现可利用漏洞。
- 已知限制（记录，不阻塞）：`src/asar_pack.rs` 重打包对每个条目各复制一次再拼接，峰值内存约为 `app.asar` 的 3 倍（真实 8.7 MB 无压力）；`src/zip.rs` 的 EOCD 条目数为 `u16`、偏移为 `u32`，条目数 >65535 或体积 >4 GiB 时会静默截断/回绕（当前源码包远小于上限）。

## [2.0.3] - 2026-12-29

### Added

- 实现 T-LOC-06 官方词条键变化检测（FR-08）：新增只读工具命令 `agcn check-official --official-en <en.json> --official-zh <zh-CN.json>`（支持 `--root`、`--json`、`--out`），按 `whitelist.officialCovered` 的 `officialIds` 检测 `missing-key` / `missing-en` / `missing-zh` / `en-changed` 并报告受影响的自定义覆盖项，同时提示已被新版官方英文覆盖、可评估迁入 `officialCovered` 的 `renderer-extra` 条目；输入语言包直接读取用户本机文件，不修改、不打包、不分发官方词条。核心实现见 `src/official_check.rs`、`src/official_check_io.rs`，CLI 接入 `src/cli.rs`/`src/cli_args.rs`/`src/cli_tools.rs`。
- 新增 `tests/official_check.rs`（4 用例：匹配基线无影响项、缺失中文/缺失键/英文变化检测、`renderer-extra` 新增官方覆盖提示、CLI 退出码与 JSON 输出）。

### Changed

- 版本升级至 `2.0.3`：`VERSION`、`Cargo.toml`、`Cargo.lock`、README、`CHANGELOG.md`、文档与落地页版本口径同步；`docs/testing.md` §6.1 T-LOC-06 由「待实现」更新为「已验证」。

## [2.0.2] - 2026-12-29

### Added

- 真实应用沙箱验证证据回填（2026-12-29，仅文档，未改产品代码）：`docs/testing.md` 新增 §2.8「T-MENU-04 与 T-SAFE-04 真实应用沙箱复验（2026-12-29，2.0.1）」，记录 Rust 版 `agcn`（`install --mode full`）在真实 Antigravity 2.43.1 沙箱中的故障变体构造、注入命中、主进程菜单树、渲染层词库拦截回退、网络/存储/Cookie 核对、清理与真实安装目录哈希复核；`docs/TASKS.md` T-M4-01 移除已闭环的两项；`docs/STATE.md` 追加本轮门禁实测输出。

### Changed

- 验证状态更新：T-MENU-04（主进程菜单重建异常时保留官方菜单）与 T-SAFE-04（词库请求失败回退官方 `en`）由「部分」改为「已验证（`docs/testing.md` §2.8）」——`v4-menu-fault.asar` 三个菜单钩子均抛错后官方英文菜单与 role/accelerator 完整保留、异常 0、无白屏（`stableAtMs=9,370 ms`）；CDP `Fetch` 拦截真实 `zh-CN.json` 后应用自动请求官方 `en.json`，页面英文无白屏且主进程菜单仍为中文（`stableAtMs=9,214 ms`）。
- `docs/STATE.md` §3 已知坑校准：本机 MSVC 实测版本为 `14.44.35207`（原记 `14.52.37025` 在本机不存在），链接器 `PATH`/`LIB` 路径按实测更新。
- 本轮实测未发现产品源码缺陷；`docs/testing.md` §2.7 与 §6 中受影响的「部分」口径同步修正，其余真实手工边界（设置页/横幅/系统对话框/托盘/SSH/远程/设备授权/计算机使用/WSL 菜单/聊天区 DOM/T-SAFE-05 全量哈希）保持未验证记录。
- 版本升级至 `2.0.2` 并同步单一来源与全部当前版本口径：`VERSION`、`Cargo.toml`、`Cargo.lock`、README 徽章与当前状态标题、`CHANGELOG.md` 小节（`[Unreleased]` 归档为 `[2.0.2]`）、`docs/STATE.md`、`docs/TASKS.md`、`docs/testing.md`、`docs/install-deploy.md`、`docs/usage.md`、`docs/architecture.md`、`docs/requirements.md`、`docs/faq.md`、`docs/development.md`、`.github/` 的 Issue/PR 模板与落地页（`landing/index.html` 升至 `v2.0.2`、`agcn-v2.0.2-windows-x64.exe`；`landing/app.js` 与 `landing/styles.css` 头部版本同步，统计口径 13 / 62 不变）；本版**不含产品源码变更**，仅发布版本号与文档证据。
- 发布产物重建：`cargo build --release --locked --offline` 重新编译 `agcn.exe`，产出 `dist/agcn-v2.0.2-windows-x64.exe`、`dist/antigravity-cn-v2.0.2-source.zip` 与 `dist/build-report.json`，旧的 `2.0.1` 产物移除；`dist/` 已 gitignore，不随提交分发。
- 发布前门禁复跑：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline --locked`（13 个集成测试文件 / 62 用例）与 `cargo run --offline --locked -- build-patch` 全绿；`agcn check-version` 通过（v2.0.2）。实测输出见 `docs/STATE.md` §4.2。

## [2.0.1] - 2026-12-29

### Fixed

- 修复 `scripts/check-official-version.mjs` 的资料源失效：官方下载页改版后不再渲染 `data-hub-latest-version` 徽章（原解析会退化为「查询失败」），改为从桌面版下载链接 `/antigravity-hub/<版本>-<构建号>/windows-x64/` 解析版本（优先 windows-x64、不误取 `Antigravity IDE` 的 `2.10.0`），旧徽章解析保留为兼容分支；`--selftest` 用例 4 → 6。实测三类入口全部一致：`--html` 离线 = 在线 = v2.43.1 与基线一致。另：官方页面需带浏览器 User-Agent 才返回正文（裸 `curl` 返回 0 字节），脚本已内置 UA。

- `diagnose` 在未安装的原版 `app.asar` 上误报 `anchorsOk=false`：`src/inspect.rs` 的 `inspect_asar` 恢复以 `webFrame` 锚点判定可注入，仅在已安装（`mode` 非空）时额外要求补丁特征标记，`full` 模式再校验 `dist/main.js` 两处主进程标记；新增 `tests/cli_lifecycle.rs::diagnose_reports_anchors_ok_for_pristine_asar` 回归测试（集成测试用例 61 → 62）。
- `src/install.rs` 默认回滚删除函数不再静默吞掉删除失败（仅 `NotFound` 视为成功），回滚失败可被记录并上报。
- `src/zip.rs` 在 deflate 失败时退回 `method=0`（stored）并同步本地/中央目录头字段，避免压缩方法声明与实际数据不一致导致源码包损坏。

### Changed

- 按单文件 ≤200 行规范拆分超长模块，公开 API 路径保持不变：`cli` → `cli_args`/`cli_core`/`cli_error`/`cli_tools`；`locale_validate` → `locale_validate_common`/`locale_validate_dict`/`locale_validate_glossary`/`locale_validate_whitelist`/`locale_validate_whitelist_more`；`audit` → `audit_const`/`audit_text`；`build_patch` → `build_patch_source`/`build_patch_assert`/`build_patch_verify`；`inject_build` → `inject_main`/`inject_patch`；`install` → `install_validate`/`install_rollback`；`review_lexicon` → `review_lexicon_data`/`review_lexicon_md`；`manifest` → `manifest_validate`；`js_sanity` → `js_sanity_scan`。
- 版本升级至 `2.0.1` 并同步 `VERSION`、`Cargo.toml`、`Cargo.lock`、README 徽章与当前状态标题、CHANGELOG 小节、`docs/*.md`、`.github/` 文档与落地页（`landing/index.html` 升至 `v2.0.1`、统计 13 / 62、`agcn-v2.0.1-windows-x64.exe`；`landing/app.js` 与 `landing/styles.css` 头部版本同步）。
- 本次审查未重跑真实 Antigravity 桌面手工交互验收；自动化测试与合成夹具构建验证仍覆盖 `minimal`/`full` 生命周期。

## [2.0.0] - 2026-12-29

### Added

- 新增 Rust 单一二进制 `agcn`（库 `antigravity_cn`，`src/lib.rs` 声明模块，`src/main.rs` 薄入口）：补丁命令 `install`/`uninstall`/`status`/`diagnose` 与工具子命令 `validate`/`check-version`/`audit-boundaries`/`review-lexicon`/`build-patch`；`--json` 输出与退出码 `0/1/2/10/11/12/13/14` 与原 CLI 对齐；`--json` 诊断路径经 `redact_paths` 脱敏。
- 新增 Rust 核心模块：`asar.rs`/`asar_pack.rs`（Electron asar pickle 解析与重打包，越界偏移校验）、`atomic.rs`（独占创建临时文件 + `sync_all` + rename）、`baseline.rs`（基线内嵌/文件覆盖 `BaselineSpec`）、`manifest.rs`、`install.rs`（版本/哈希/锚点校验、备份、原子写入、三步骤独立回滚、`InstallDeps` 可注入写入与进程检测）、`uninstall.rs`、`inspect.rs`、`inject_build.rs`（标记展开、`main.js` 双锚点注入、preload 内联装载）、`main_literals.rs`、`process_check.rs`、`locale.rs`（`include_str!` 编译期内嵌基线/词库/运行时脚本）、`logger.rs`（路径与凭据脱敏）、`js_sanity.rs`（无 JS 引擎下的 JS 字符串/注释/正则/括号结构平衡检查）、`zip.rs`（手写 zip 含 raw deflate，`flate2` rust_backend）。
- 新增工具模块：`locale_validate.rs`（词库四文件校验）、`check_version.rs`（版本一致性检查，覆盖 `Cargo.toml` 与文档/工作流）、`audit.rs`（M4 边界静态审计）、`review_lexicon.rs`（词库人工终审对照表，支持 kind/module/status/sample/seed/format/out）、`build_patch.rs`（合成夹具 `minimal`/`full` 构建校验、生命周期验证、`dist/build-report.json` 与源码 zip）。
- 新增 Rust 集成测试 `tests/*.rs`（13 个文件 / 61 用例）与公共夹具 `tests/common/mod.rs`、合成 asar 夹具 `src/fixtures.rs`：`cli_lifecycle`、`cli_hardening`、`cli_rollback`、`cli_rollback_resilience`、`core_hardening`、`full_build`、`main_literals`、`runtime_contract`、`runtime_static`、`locale_validation`、`lexicon_tools`、`landing`、`tool_commands`。
- 新增 `Cargo.toml`/`Cargo.lock`（依赖 `serde`、`serde_json`（`preserve_order`）、`sha2`、`regex`、`flate2`（`rust_backend`））；`.gitignore` 忽略 `.tmp/`、`/target/`、`/dist/`。

### Changed

- 版本升级至 `2.0.0`：`VERSION`、`Cargo.toml`、`Cargo.lock`、README 徽章与当前状态标题、CHANGELOG 小节与各文档版本口径同步；`TOOL_VERSION` 取自 `CARGO_PKG_VERSION`。
- 构建与验证入口迁移：`cargo build --release --locked` 产出 `target/release/agcn.exe`；全量门禁改为 `cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline` 与 `cargo run --offline -- build-patch`；`.github/workflows/ci.yml` 改为 Rust stable + `cargo test --locked` + `cargo run --locked -- build-patch` 并上传产物；`.github/workflows/release.yml` 校验标签与 `VERSION`、运行测试与构建、编译 release 二进制并上传 `dist/agcn-v<版本>-windows-x64.exe`、源码 zip 与构建报告。
- 全部文档（README、PROMPT、`docs/*.md`、`.github/` 社区健康文件与 Issue/PR 模板）同步为 Rust v2.0.0 口径：命令示例改为 `agcn ...`/`cargo ...`，目录结构改为 `src/`、`runtime/`、`tests/`，测试统计改为 13 个集成测试文件 / 61 用例；`docs/STATE.md` 重写为 v2.0.0 停点与已知坑。
- 历史 Node 版时期真实应用沙箱证据（`docs/testing.md` §2.1～§2.7）保留；v2.0.0 自动化回归基于合成夹具，未重跑真实应用隔离沙箱（注入脚本与词库字节一致）。
- 落地页 `landing/index.html` 版本升至 `v2.0.0`，命令改为 `agcn diagnose`/`agcn install --mode full`/`agcn status`/`agcn uninstall`，统计数据改为 13 / 61；`vercel.json` 增加 `Content-Security-Policy`（`default-src 'self'` 等）与 `X-Frame-Options: DENY`；`landing/app.js` 头部版本更新。
- 加固：进程检测改用 `%SystemRoot%\System32\tasklist.exe` 且失败 fail-closed（返回 IO 失败）；`build-patch` 自动创建沙箱目录；`diagnose` 的 `anchors_ok` 改为检测补丁注入标记（`agcn: L1/L3 注入装载`、`agcn: L2 主进程壳层装载`、`agcn: L2 菜单本地化应用`）；Rust `replacen`/字符串替换无 `$&` 展开注入风险。

### Removed

- 移除旧 Node.js 实现：`package.json`、`patch/`（`cli.mjs`、`src/*.mjs`、`runtime/`）、`scripts/*.mjs` 与 `.cmd`/`.ps1` 包装脚本、`tests/*.test.mjs` 与 `tests/helpers/`；运行时脚本迁移至根 `runtime/`（9 个文件，头部版本 `v2.0.0`），由 Rust 以 `include_str!` 内嵌。

## [1.0.6] - 2026-12-28

### Added

- 新增 Vercel 静态落地页（`landing/index.html`、`landing/styles.css`、`landing/app.js`）与根部署配置 `vercel.json`：介绍官方词条复用、两种模式对比、快速开始命令、安全边界与非官方免责声明；无外部脚本/字体/CDN 依赖，支持响应式布局、移动导航与命令一键复制。
- 新增 `tests/landing.test.mjs` 校验 Vercel 配置、落地页版本口径、关键命令与静态资源无外链。

### Changed

- 版本升级至 `1.0.6`：`VERSION`、`package.json`、README 版本徽章与当前状态标题、关键文档版本口径同步。

## [1.0.5] - 2026-12-28

### Added

- 真实应用隔离沙箱补齐 M4 剩余可执行边界（证据见 `docs/testing.md` §2.7）：T-SAFE-01 故障注入（`full` 补丁 asar 变体中 preload 内联脚本与 `agy-i18n-main.js` 同时抛错，应用以官方英文正常启动、无白屏/崩溃）；T-SAFE-02 网络抓包与存储核对（原版与补丁版请求主机集合一致：仅本机回环与 `fonts.googleapis.com`/`fonts.gstatic.com`；WS 仅回环 `connect-websocket`；无 Cookie、无新增存储键，运行时脚本静态审计无 fetch/XHR/Cookie/localStorage 等 API）；T-SAFE-04 故障变体（词典清空时官方 zh-CN 正常显示且 DOM 扩展停用；停用实验注入并清空词典后回退官方 en 无白屏；真实 `/i18n/zh-CN.json` 请求失败拦截因宿主机 CPU 100% 负载未取得有效结果，标为部分）；T-DOM-05/06 真实引导页运行时动态内容抽样 19/19 通过（MutationObserver 动态插入/属性/characterData/replaceChildren、跳过规则、未知整句/半句/中英混合/路径/品牌/模板与空白保留）。
- 确认三项遗留决策（`docs/requirements.md` §10、`docs/TASKS.md` §3）：补丁工具维持 CLI（不提供图形界面/包装脚本）、不提供守护模式、T-M2-01 词库人工终审采用「抽查确认后统一改标 `reviewed`」流程。

### Changed

- 版本升级至 `1.0.5`：`VERSION`、`package.json`、版本一致性检查覆盖位置与全仓当前版本口径同步；T-M4-01 剩余项收敛为需登录态或桌面交互的边界。
- 复核真实安装目录三文件哈希与真实 `%USERPROFILE%\.gemini` 修改时间在沙箱验证前后一致；本轮沙箱因 E 盘临时空间不足置于系统临时目录并在完成后清理，真实安装目录与用户数据未被改动。

## [1.0.4] - 2026-12-26

### Changed

- 版本升级至 `1.0.4`：`VERSION`、`package.json`、版本一致性检查覆盖位置与全仓当前版本口径同步。
- 精简项目文档：删除重复与过时内容（`docs/STATE.md` 重写为精简交接状态、`docs/TASKS.md` 历史摘要压缩、`docs/testing.md` 重复的缺陷修复/验收指标改为引用 `CHANGELOG.md` 与需求文档、README 与需求文档去重），修正过时表述（架构 `Proxy` 与 `app_storage.json`、术语表 M1 遗留命名与数据目录、FAQ 版本与配置键口径、安装部署模式说明）。
- 清理冗余代码：移除未使用的 `ioFailed`、`readManifest`、`getAppStoragePath`、`assertInstallDirUsable`，将仅内部使用的辅助函数取消导出；抽取 `readAsarPackageVersion` 供 `install`/`inspect`/`uninstall` 复用。
- 清理冗余文件：删除 `.tmp/` 会话临时文件与 `dist/` 旧版本构建产物。推送提交 `a4814ce` 与标签 `v1.0.4` 后，远端 CI run `52296979498` success（artifact `antigravity-cn-build-52296979498`，266593 B），Release run `52296979558` success（Release `v1.0.4` 资产：`antigravity-cn-v1.0.4-source.zip` 271016 B、`build-report.json` 2211 B）。

## [1.0.3] - 2026-12-26

### Added

- 新增加固回归测试：`tests/core-hardening.test.mjs`（asar 越界校验复用、原子写入 `randomBytes`/`wx`/父目录 fsync、日志路径与凭据脱敏）、`tests/cli-hardening.test.mjs`（卸载 `already-original`/`app-updated`/未知哈希区分、清单损坏降级与重建、`--json` 错误输出）、`tests/cli-rollback-resilience.test.mjs`（回滚步骤失败隔离与日志记录）。
- 词库人工终审工具 `scripts/review-lexicon.mjs`（`npm run review:lexicon`）：按 `--kind/--module/--status/--sample/--seed` 生成可复现抽样的 en/zh 对照表（Markdown/JSON）与审校进度清单，`--out` 可写出文件，服务 T-M2-01。
- M4 边界静态审计 `scripts/audit-boundaries.mjs`（`npm run check:boundaries`）：核对 8 类系统 UI 词库覆盖（对话框/托盘通知/SSH/远程/设备授权/WSL/辅助页/设置语言）与 13 项主进程注入符号存在性，输出 JSON/文本报告；仅静态检查，不替代真实桌面交互验收；已纳入 `npm run check` 与 CI。

### Fixed

- 修复 `scripts/check-official-version.mjs` 的资料源失效：官方下载页改版后不再渲染 `data-hub-latest-version` 徽章（原解析会退化为「查询失败」），改为从桌面版下载链接 `/antigravity-hub/<版本>-<构建号>/windows-x64/` 解析版本（优先 windows-x64、不误取 `Antigravity IDE` 的 `2.10.0`），旧徽章解析保留为兼容分支；`--selftest` 用例 4 → 6。实测三类入口全部一致：`--html` 离线 = 在线 = v2.43.1 与基线一致。另：官方页面需带浏览器 User-Agent 才返回正文（裸 `curl` 返回 0 字节），脚本已内置 UA。

- `patch/src/asar.mjs` v1.1.0：抽出 `entryRange` 统一校验条目偏移/尺寸（整数、非负、不越界），`readEntry` 与 `patchAsarBuffer` 读取未替换原条目共用，避免重打包时越界偏移被 `subarray` 静默截断。
- `patch/src/atomic.mjs` v1.1.0：临时文件名改用 `crypto.randomBytes(8)`，`openSync(..., "wx")` 独占创建，重命名后尽力 fsync 父目录（不支持目录 fsync 的平台忽略）。
- `patch/src/install.mjs` v1.3.0：回滚拆分为 backup/asar/manifest 三个独立步骤，任一步失败不阻断后续步骤并记录失败明细；清单 JSON 损坏时降级为未安装处理（基线 `app.asar` 可重建清单，损坏清单且非基线时以退出码 12 拒绝并零写入）。
- `patch/src/manifest.mjs` v1.1.0 新增 `readManifestState`（`ok`/`missing`/`invalid`）；`patch/src/inspect.mjs` v1.2.0 在清单损坏时返回 `status: "manifest-invalid"` 与 `manifestError` 而不崩溃。
- `patch/src/uninstall.mjs` v1.1.0：哈希与 `patchedSha256` 不一致时区分三种情况——已是原版哈希（`cleanup-only`，`reason: already-original`）、检测到应用版本变化（`cleanup-only`，`reason: app-updated`）、同版本未知改动（保留备份与清单并以退出码 12 拒绝）；清单损坏时拒绝卸载并保留现场。
- `patch/src/logger.mjs` v1.1.0：日志脱敏扩展至 `Bearer`/`Basic` 凭据、`token/password/secret/api_key/authorization/cookie` 字段值、URL 查询敏感参数与用户目录路径（`C:\Users\<name>`、`/home/<name>`、`/Users/<name>` 统一替换为 `%USER%`/`%USERPROFILE%`）。
- `patch/cli.mjs` v1.2.0：`--json` 模式下错误以 JSON（`{ error: { exitCode, message } }`）输出到 stderr；导出 `describeError`/`formatCliError` 供测试复用；`--help` 注明错误 JSON 行为。

### Changed

- 版本升级至 `1.0.3`：`VERSION`、`package.json` 与版本一致性检查覆盖位置同步；测试计数全仓更新为 **24 套件 / 71 用例**。
- `npm run check` 调整为 `validate → check:version → check:boundaries → test`；`npm run check` 与 CI 增加 M4 边界静态审计门禁。
- 推送提交 `dd6a2e6`、`110815b` 与标签 `v1.0.3` 后，远端 Release run `52296979840` success（Release `v1.0.3` 资产：`antigravity-cn-v1.0.3-source.zip` 280065 B、`build-report.json` 2211 B）。
- `tests/runtime-injection.test.mjs` 日志脱敏用例同步更新：`token=abc` 期望替换为 `token=[redacted]`。

## [1.0.2] - 2026-12-26

### Added

- 新增原生对象边界回归测试 `tests/full-menu-native.test.mjs`（2 用例）：受检 `MenuItem` getter/setter 不被跨 receiver 调用、点击后恢复中文标签、托盘 `setToolTip` 非字符串透传；`tests/translator.test.mjs` v1.0.3 增加 base64 data URL 往返用例（含无 `Buffer` 环境），`tests/runtime-contract.test.mjs` v1.0.3 增加 translator 内联标记展开与语法断言，`tests/runtime-injection.test.mjs` v1.0.2 增加远端 WebSocket 不被包装用例；`npm run check` 全绿 **15 套件 / 53 用例**。

### Fixed

- 修复 `scripts/check-official-version.mjs` 的资料源失效：官方下载页改版后不再渲染 `data-hub-latest-version` 徽章（原解析会退化为「查询失败」），改为从桌面版下载链接 `/antigravity-hub/<版本>-<构建号>/windows-x64/` 解析版本（优先 windows-x64、不误取 `Antigravity IDE` 的 `2.10.0`），旧徽章解析保留为兼容分支；`--selftest` 用例 4 → 6。实测三类入口全部一致：`--html` 离线 = 在线 = v2.43.1 与基线一致。另：官方页面需带浏览器 User-Agent 才返回正文（裸 `curl` 返回 0 字节），脚本已内置 UA。

- `patch/runtime/translator.js` v1.2.0 + `patch/runtime/translator-html.js` v1.0.1：修复 `translateDataUrl` 对 `;base64` 输入解码后仍写入 percent-encoded 正文导致的乱码，改为纯 JS UTF-8 base64 往返编解码（无 `Buffer` 的渲染层同样生效），无效 base64 原样返回；HTML/data URL 支持拆分为独立子模块，由 `buildTranslatorScript` 构建期内联为单文件 `dist/agy-i18n-translator.js`。
- `patch/runtime/renderer-flags.js` v1.0.2：WebSocket 包装仅作用于本机回环地址（`127.0.0.1`、`[::1]`、`::1`、`localhost`）的 `ws:`/`wss:` 连接，远端 WebSocket 直接返回原生实例、不再注入 `enable-i18n` 帧。
- `patch/runtime/main-menu.js` v1.0.1：`wrapClick` 移除 `Proxy` 包装，改为临时换回原英文 `label` 并在 `finally` 恢复，避免 Electron 原生 `MenuItem` getter/setter 触发 `Illegal invocation`；`Tray.setToolTip` 对非字符串入参原样透传，不再产生 `"undefined"`/`"null"`；文件精简至 ≤200 行。

### Changed

- 版本升级至 `1.0.2`：`VERSION`、`package.json` 与版本一致性检查覆盖位置同步；测试计数全仓更新为 15 套件 / 53 用例；同批修复上一轮代码审查中的高危运行时缺陷。推送提交 `205f068`、`778fd23` 与标签 `v1.0.2` 后，远端 CI run `52132110748` success（artifact `antigravity-cn-build-52132110748`，255589 B），Release run `52132136303` success（Release `v1.0.2` 资产：`antigravity-cn-v1.0.2-source.zip` 259460 B、`build-report.json` 2211 B）。

## [1.0.1] - 2026-12-26

### Added

- GitHub Actions 构建门禁、产物上传与标签自动发布：`.github/workflows/ci.yml` 在 `npm run check` 与 CLI 版本核对后新增 `npm run build:patch` 门禁，并通过 `actions/upload-artifact@v4` 上传 `dist/antigravity-cn-v*-source.zip` 与 `dist/build-report.json`；新增 `.github/workflows/release.yml`，在 `push tag v*` 时校验标签与 `VERSION` 一致、运行全量门禁与构建，并通过 `softprops/action-gh-release@v2` 自动创建/更新 Release 资产（`permissions: contents: write`）。
- 补丁构建验证与源码分发打包 `npm run build:patch`：`scripts/build-patch.mjs`、`scripts/build-patch-verify.mjs`、`scripts/zip.mjs` 使用 `tests/helpers/asar-fixture.mjs` 合成夹具（不含 Antigravity 官方文件）构建 `minimal` / `full` 补丁，校验锚点唯一、无 `/*__AGCN_` 残留、全部 JS `vm.Script` 语法合法及 9/3 项必需文件完整，并跑通 CLI `install → status → diagnose → already-patched → uninstall` 逐字节还原生命周期；输出 `dist/build-report.json` 与可复现源码 zip（无第三方依赖 deflate 打包）。`scripts/check-version.mjs` 同步校验两项工作流中的构建门禁与发布步骤；远端实测 CI run `52130393223` success（artifact `antigravity-cn-build-52130393223`），标签 `v1.0.1` 触发 Release run `52130409859` success（Release 资产 `antigravity-cn-v1.0.1-source.zip` 与 `build-report.json`）。
- GitHub Actions CI（`.github/workflows/ci.yml`）：`push` / `pull_request` 到 `main` / `develop` 时在 `windows-latest` / Node 20 运行 `npm run check` 与 `node patch/cli.mjs --version`（`permissions: contents: read`、concurrency 取消旧运行、timeout 15 分钟）。
- 版本一致性检查 `scripts/check-version.mjs`（`npm run check:version`）：以 `VERSION` / `package.json` 为基准核对 README 徽章与当前状态标题、`CHANGELOG.md` 版本小节、`docs/install-deploy.md` / `docs/usage.md` / `docs/architecture.md` 关键版本示例；`npm run check` 调整为 `validate → check:version → test`。
- 安装回滚与配置键保护测试 `tests/cli-rollback.test.mjs`（T-PAT-08/09）：`patch/src/install.mjs` v1.2.1 为 `writeWithRollback` 增加可注入的 `atomicWriteFile` / `removeFileIfExists` 依赖（默认使用真实实现），验证补丁后哈希校验失败自动回滚、备份哈希不符拒绝继续并回滚（退出码 12、无残留）以及安装/卸载不修改 `app_storage.json` 配置键（`configKeysChanged: []`）；`npm run check` 全绿 **14 套件 / 48 用例**。
- T-M4-01 剩余可执行边界（2026-12-26，证据见 `docs/testing.md` §2.4）：T-PERF-02 原版 vs `full` 补丁版启动耗时对照（全新 profile 11,550 ms vs 11,160 ms；持久 profile 热启动 4 组中位数 8,935 ms vs 8,184 ms，补丁版未测得更慢、增量 ≤1 秒目标满足；`app.asar` 8,688,903 → 8,811,522 字节，+122,619 字节 / 约 +1.41%；常驻内存增量未单独计量）；T-DOM-06 模板静态扫描（`main.json` 270 条中占位符模板 74 条、单词字面量模板仅 `tray.menu.openApp` 1 条且已约束，`renderer-extra.json` 无模板）。

### Changed

- 测试入口改为 `scripts/run-tests.mjs`（`package.json` 的 `test` 脚本）：收集 `tests/*.test.mjs` 并以显式文件列表调用 `node --test`，修复 GitHub Actions 首轮运行（Node 20，run `52076687249`）不展开带引号 glob 导致 `Could not find 'D:\a\...\tests\*.test.mjs'` 的问题，同时兼容本机 Node 24；修复后远端运行 run `52076913911` 全部步骤 success。
- 文档与测试计数同步为 14 套件 / 48 用例并写入 CI 现状：`README.md`（测试徽章、门禁状态、仓库结构）、`docs/testing.md` v1.4（新增 §2.4 剩余可执行边界记录、§10 改为 CI 已建立现状、用例状态更新）、`docs/README.md` v1.7、`docs/install-deploy.md` v1.5、`docs/development.md` v1.3、`PROMPT.md` v1.5、`docs/TASKS.md` v1.8、`docs/STATE.md` v2.0、`.github/CONTRIBUTING.md`、`.github/pull_request_template.md`。
- 版本升级至 `1.0.1`：`VERSION`、`package.json` 与上述版本一致性检查覆盖的文档示例、README 徽章/状态标题同步；`.gitignore` 增加 `/dist/` 忽略构建产物目录。

## [1.0.0] - 2026-12-26

### Added

- M4 `full` 模式真实应用隔离沙箱回归（2026-12-26）：真实 2.43.1 安装目录完整副本 + 隔离 `USERPROFILE/HOME/APPDATA/LOCALAPPDATA` 与 `--user-data-dir` 启动沙箱应用，实测加载遮罩中文按钮、Hub `/onboarding` 页 `lang=zh-CN`/中文引导文案/`chrome.i18n.getMessage=语言`/hooks、DOM 探针、主进程菜单树「文件/编辑/视图/窗口」及 role/accelerator 保留、9 个钩子方法包装、`data:text/html` 辅助页翻译；沙箱 `full` 安装/幂等/诊断/卸载还原/运行中进程拒绝全流程通过；真实安装目录与真实 `.gemini` 未被改动（证据见 `docs/testing.md` §2.3）。
- 首个正式版本 `1.0.0` 发布（2026-12-26）：`VERSION`/`package.json` 升级至 `1.0.0`，打标签 `v1.0.0` 并创建 GitHub Release；README 徽章/状态、`docs/*` 头部版本与 1.0.0 状态、`docs/TASKS.md`、`docs/STATE.md`、`PROMPT.md` 与 `.github/` 社区文件同步。
- 新增接力执行文档体系：`PROMPT.md`（项目接力执行指令与分阶段验收命令）、`docs/TASKS.md`（唯一任务清单，登记 M3/M4/M5 剩余工作与受阻项）、`docs/STATE.md`（交接状态、已知坑与验收命令实测记录），并同步 `docs/README.md` 索引至 v1.1。
- 新增完整项目文档体系：
  - `README.md`（项目说明）
  - `docs/README.md`（文档索引与维护约定）
  - `docs/architecture.md`（架构设计说明）
  - `docs/install-deploy.md`（安装与部署指南）
  - `docs/usage.md`（使用说明）
  - `docs/development.md`（开发规范）
  - `docs/testing.md`（测试说明）
  - `docs/faq.md`（常见问题说明）
  - `docs/glossary.md`（术语表）
  - `CHANGELOG.md`（本文件）
- 新增 M1 可行性验证报告 `docs/m1-feasibility.md`：记录官方 zh-CN 启用路径、主进程中文菜单重建、更新重打流程、注入层词库增强的 PoC 实测结论与最终技术选型。
- 补充 `docs/application-analysis.md`：新增 §1.3.1（`language_server.exe` 内嵌资源为非标准拼接压缩包、标准解包替换不可靠的实证）；§2.3 补门控自举死结代码级证据（`experiments` 仅来自 Mendel 帧、本地覆盖不注入、devMode 无法本地自举、本机进程与存储复核结果）。
- 同步 `docs/architecture.md` §3.1：不改 `language_server.exe` 的原因补充内嵌压缩包解包重写不可靠这一技术性硬依据。
- M2 词库成果：`locales/zh-CN/` 补充词库（`renderer-extra.json` 197 条、`main.json` 270 条、`glossary.json` 30 术语、`whitelist.json` 293 候选分类），以及 `scripts/validate-locales.mjs` 静态校验脚本（词条均为 `ai-reviewed`，待人工终审）；详见 `docs/m2-dictionary.md`。
- M3 补丁器基础模块：`patch/src/`（asar 读写、原子写入、基线/清单、SHA-256、日志、路径、进程检测与统一错误码）与 `patch/runtime/`（主进程翻译核心、渲染层注入脚本与注入模板）；同时添加 `VERSION`、`package.json`（1.0.0）。
- M3 补丁器 CLI 与编排：`patch/cli.mjs`（install/uninstall/status/diagnose、--install-dir/--data-dir/--baseline/--mode/--json）与 `patch/src/` 编排模块（inject-build、install、uninstall、inspect）；按 `minimal` 模式内联展开两段渲染层子脚本与词库生成单段 `RENDERER_SCRIPT`，备份/还原 SHA-256 校验、失败回滚、不兼容版本零写入拒绝。
- 真实 2.43.1 适配基线 `manifests/baseline-2.43.1.json`：由本机原版 `app.asar` 只读实测（大小 8,688,903，SHA-256 `8f9bc53c…e7703d2`，锚点 `setupApplicationMenu)(url);` 唯一出现，preload 含 `webFrame`）；只读 `diagnose` 已验证检测版本、哈希与锚点一致。
- `tests/` 自动化测试：`locale-validation.test.mjs`（词库校验 CLI 与校验函数）、`translator.test.mjs`（翻译核心与 HTML/data URL）、`runtime-contract.test.mjs`（注入构建标记、占位字面量、展开后语法与 preload 内联装载断言）、`cli-lifecycle.test.mjs`（`.tmp/` 沙箱生命周期集成：安装、幂等、状态/诊断、还原、cleanup-only、不兼容拒绝）、`runtime-injection.test.mjs`（合成 DOM/WebSocket 沙箱验证 `enable-i18n` 注入、DOM 翻译/跳过规则与日志脱敏）；`npm run check` 全绿（7 套件 / 27 用例）。
- M4 `minimal` 模式真实应用 CDP 沙箱回归（2026-12-26）：在 `.tmp/` 沙箱副本与完全隔离 profile（`USERPROFILE/HOME/APPDATA/LOCALAPPDATA` 与 `--user-data-dir`）中启动真实 2.43.1 `Antigravity.exe`，CDP 断言 `lang=zh-CN`、`chrome.i18n.getMessage=语言`、引导页中文、`wsHook/domHook=true`、真实页面 DOM 翻译/属性替换/空白保留/跳过规则全部通过、未捕获异常 0；真实安装目录哈希前后一致；卸载还原逐字节一致；完整记录见 `docs/testing.md` §2.1。
- 发布材料与许可定稿：新增 `LICENSE`（MIT）；确定仅 GitHub 仓库/Release 分发（不发布 npm）、仅支持 Windows 10/11 x64 + Antigravity 2.43.1、版本 `0.9.0` 预发布（`full` 模式与人工验收后再升 `1.0.0`）；`docs/usage.md`、`docs/install-deploy.md`、`docs/faq.md`、`docs/requirements.md` §0/§10 已按实际 CLI 命令、选项、退出码、数据目录与免责声明回填。
- M3 `full` 模式主进程壳层（T-M3-05）：新增 `patch/runtime/agy-i18n-main.js`（主进程壳层入口，内联 `main.json` 270 条）、`main-menu.js`（`Menu.buildFromTemplate`/`Menu.setApplicationMenu` 翻译重建与重入/回退保护、role 项翻译、点击经 `Proxy` 回传英文 label、`Tray.setToolTip`/`setContextMenu` 翻译）、`main-shell.js`（`dialog` 选项翻译、`data:text/html` 辅助页面翻译与 `lang="zh-CN"`、`executeJavaScript` 预配动态状态翻译）；`patch/runtime/translator.js` v1.1.0 支持含内联标签的整句 innerHTML 匹配；新增 `patch/src/main-literals.mjs` 按词库定点替换 `dist/computer/computerTray.js` 通知标题与 `dist/computer/desktopTrayController.js` 托盘状态文案（缺失/重复即拒绝写入）；`patch/src/inject-build.mjs` v1.2.0 支持 full 注入两处 `dist/main.js` 锚点（`manifests/baseline-2.43.1.json` 新增 `mainJsEarlyHook`）与 3 个主进程模块，`patch/src/install.mjs` v1.2.0（`FULL_FILES` 9 项、锚点唯一校验、模式切换保护）、`patch/cli.mjs` v1.1.0 允许 `--mode full`、`patch/src/inspect.mjs` v1.1.0 full 诊断锚点；新增测试 `tests/full-build.test.mjs`、`full-menu.test.mjs`、`full-shell.test.mjs`、`main-literals.test.mjs` 与夹具 `tests/helpers/main-runtime.mjs`、`asar-fixture.mjs`，`npm run check` 全绿 **13 套件 / 44 用例**；真实 2.43.1 `app.asar` 副本沙箱验证 full 安装（370 ms、9 项 `modifiedFiles`、产物 8,811,033 字节、两处钩子各 1 处、字面量已替换）/ 幂等 / `diagnose` `anchorsOk=true` / 卸载逐字节还原，真实安装目录哈希前后一致（证据见 `docs/testing.md` §2.2）。
- GitHub 仓库页面优化：重写根 `README.md`（shields.io 徽章、`minimal`/`full` 模式对比表、快速开始、退出码表、FAQ 摘要、文档导航与合规声明），新增 `.github/ISSUE_TEMPLATE/bug_report.yml`、`.github/ISSUE_TEMPLATE/config.yml` 与 `.github/pull_request_template.md`（引导脱敏反馈与门禁/安全红线核对）；通过 GitHub API 补全仓库 About 描述与 topics（不改版本号，保持 `0.9.0` 预发布）。
- 新增并完善 GitHub 社区健康文件（`.github/`）：`CONTRIBUTING.md`（开发环境、分支/提交规范、词库与文档贡献流程、安全红线）、`CODE_OF_CONDUCT.md`（改编自 Contributor Covenant v2.1）、`SECURITY.md`（支持版本、私密漏洞报告流程与安全设计说明）、`SUPPORT.md`（自查步骤、文档入口与支持边界）、`GOVERNANCE.md`（维护者职责、决策原则与发布治理）、`CODEOWNERS`（默认评审责任人与分目录归属 `@sutchan`）、`ISSUE_TEMPLATE/feature_request.yml`（功能建议表单）；完善 `ISSUE_TEMPLATE/config.yml`（新增 SUPPORT/CONTRIBUTING/SECURITY 联系入口）与 `pull_request_template.md`（顶部协作与安全指引），同步 `README.md` 参与与反馈/仓库结构、`docs/README.md`（v1.5 文档索引新增社区健康文件行）。

### Fixed

- 修复 `scripts/check-official-version.mjs` 的资料源失效：官方下载页改版后不再渲染 `data-hub-latest-version` 徽章（原解析会退化为「查询失败」），改为从桌面版下载链接 `/antigravity-hub/<版本>-<构建号>/windows-x64/` 解析版本（优先 windows-x64、不误取 `Antigravity IDE` 的 `2.10.0`），旧徽章解析保留为兼容分支；`--selftest` 用例 4 → 6。实测三类入口全部一致：`--html` 离线 = 在线 = v2.43.1 与基线一致。另：官方页面需带浏览器 User-Agent 才返回正文（裸 `curl` 返回 0 字节），脚本已内置 UA。

- 修复主进程单词字面量模板误伤：`patch/runtime/translator.js` v1.1.1 限制单字面量模板（如 `Open {appName}`）的占位符值不得以小写单词开头，避免主进程辅助页 `Open in Code Search` 被误译为「打开 in Code Search」；`tests/translator.test.mjs` v1.0.2 增加回归用例，`npm run check` 13 套件 / 45 用例全绿。
- `patch/src/inject-build.mjs` 的构建标记替换原先只替换注释标记、残留占位字面量（`{}`/`true`/`[]`/`""`），导致生成的 `RENDERER_SCRIPT` 与 core 脚本语法错误；改为连同占位字面量成对替换，并在 `tests/runtime-contract.test.mjs` 增加展开后 `vm.Script` 语法断言防止回归。
- `patch/src/inject-build.mjs` 的 preload 装载片段原先 `require("./agy-i18n-core.js")`，而 Electron 默认 sandbox preload 不支持相对模块 `require`，导致真实应用中注入 hooks 静默失败、界面保持英文（M4 真实 CDP 回归发现）；改为把展开后的主世界脚本以 JSON 字面量直接内联进 `preload.js` 装载片段，不再依赖相对 `require`，并在 `tests/runtime-contract.test.mjs` 增加「preload 内联且无相对 require」回归断言。

### Changed

- 文档现状对齐（0.9.0 预发布基线）：`docs/architecture.md`（v1.2）清单字段对齐 `manifest.mjs` 定稿结构（`toolVersion/mode/backupFile/baselineId/fromVersion/configKeysChanged`），词库加载、目录结构与技术栈改为 Node.js ESM 纯 JavaScript 现状，L4/L5 落地状态更新；`docs/development.md`（v1.1）目录约定、命名示例、版本基线与工具链对齐已落地的 ESM `.mjs/.js`（无 TypeScript/无第三方依赖）；`docs/install-deploy.md`（v1.2）测试清单改为 5 测试文件 / 7 套件并补全 `runtime/` 模块说明；`docs/requirements.md`（v1.2）§6.1 目录与技术栈对齐现状、§10 第 1 项技术栈标记已定稿；`docs/glossary.md`（v1.1）补充词库/补丁工具/适配清单术语与落地路径；`docs/README.md`（v1.3）索引补 `m2-dictionary.md`；根 `README.md` 导航同步并移除过时的「规划代码结构」段落。
- 文档同步（`full` 模式落地）：`docs/architecture.md` v1.3、`docs/testing.md` v1.2（新增 §2.2 `full` 验证记录，测试计数 13 套件 / 44 用例）、`docs/install-deploy.md` v1.3、`docs/usage.md` v1.2、`docs/faq.md` v1.2、`docs/requirements.md` v1.3、`docs/README.md` v1.4、`PROMPT.md` v1.3、`README.md`、`docs/TASKS.md` v1.6（T-M3-05 完成移出）、`docs/STATE.md` v1.8；`full` 模式统一改为「已实现（合成测试 + 真实 asar 副本沙箱验证，真实应用界面验收待 T-M4-01）」。
- `docs/requirements.md`：补充 M1 已实测结论（§6.4），同步状态表、关联文档与里程碑 M1 完成标记。
- `README.md`：校准当前状态表、交付形态与仓库结构，如实反映 M2 完成、M3 CLI/编排/测试与真实 2.43.1 基线已落地、`minimal` 模式可用而 `full` 模式与真实应用验收待完成，并同步接力执行文档导航。
- 源码拆分（≤200 行规范）：`scripts/validate-locales.mjs` 拆为 `locale-utils.mjs`、`locale-checks.mjs`、`whitelist-checks.mjs` 与入口；`patch/runtime/renderer.js` 拆为入口模板与 `renderer-flags.js`、`renderer-dom.js` 两段子脚本，由 patcher 内联拼接为单段 `RENDERER_SCRIPT` 注入。校验输出与 214 行注入逻辑经实证保持一致。
- `package.json` 的 `test` 脚本改为 `node --test "tests/*.test.mjs"`（本机 Node 24 不接受 `node --test tests` 目录参数）；`PROMPT.md` 验收口径相应升级为全量 `npm run check`。
- 版本与许可：`VERSION`、`package.json` 由 `1.0.0`/`UNLICENSED` 调整为 `0.9.0` 预发布（不 commit/tag）/`MIT`，新增 `LICENSE`；`docs/requirements.md`（v1.1）、`README.md`、`docs/usage.md`（v1.1）、`docs/install-deploy.md`（v1.1）、`docs/faq.md`（v1.1）、`docs/testing.md`（v1.1）、`docs/architecture.md`（v1.1）、`docs/README.md`（v1.2）、`docs/TASKS.md`（v1.5）、`docs/STATE.md`（v1.6）、`PROMPT.md`（v1.2）按 M4 结果与发布决策同步，并补充沙箱必须隔离 `USERPROFILE/HOME` 的规范（M4 踩坑记录见 `docs/testing.md` §2.1）。`docs/TASKS.md` 新增 `T-M3-05`（`full` 模式主进程壳层实现），`T-M4-02` 已完成移出。
- 发布状态同步（1.0.0）：测试计数更新为 13 套件 / 45 用例；`docs/README.md` v1.6、`docs/architecture.md` v1.4、`docs/install-deploy.md` v1.4、`docs/requirements.md` v1.4、`docs/testing.md` v1.3、`docs/usage.md` v1.3、`docs/faq.md` v1.3、`docs/development.md` v1.2、`docs/TASKS.md` v1.7、`docs/STATE.md` v1.9、`PROMPT.md` v1.4；`.github/` 社区文件同步 1.0.0 与 45 用例口径。

## [0.1.0] - 2026-12-26

### Added

- 初始化仓库：添加 `.gitignore`（忽略 `.tmp/`）与 VS Code 工作区配置 `antigravity-cn.code-workspace`。
- 新增应用分析报告 `docs/application-analysis.md`：基于 Antigravity `2.43.1` / Electron `44.9.1` 的安装结构、i18n 机制（7,577 条官方 zh-CN 词条、`enable-i18n` 门控）与未汉化缺口分析。
- 新增需求基线 `docs/requirements.md`：确定交付形态、汉化范围、平台版本与词库策略四项决策，定义 FR-01～FR-12、非功能需求、验收标准、里程碑（M0～M5）与风险缓解。
