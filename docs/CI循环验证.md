# CI 循环验证机制

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/CI循环验证.md` |
| 版本 | v1.2 |
| 日期 | 2026-12-29 |
| 状态 | 现行（机制已落地，本地 mock 验证全部分支；真实凭据与 IDE 自动化由主理人/用户后续配置） |
| 关联文档 | `docs/development.md`、`docs/testing.md`、`docs/STATE.md`、`docs/README.md`、`CHANGELOG.md` |

本地提交后自动触发 GitHub Actions（workflow `CI`，见 `.github/workflows/ci.yml`）与 Vercel 落地页（`vercel.json` → `landing/`）部署，并持续轮询直到两条链路全绿；失败时生成结构化诊断报告供 CodeBuddy 自动化代理修复，达到上限或外部阻塞时明确停机。

本机制**永不自动**：打 `v*` 标签、发 Release、升级依赖或改写 `Cargo.lock`、修改 `VERSION` 或版本号展示槽位、修改 `.github/workflows/*` 或 `.githooks/*`、force push、改动真实 Antigravity 安装目录与用户数据。

## 1. 架构与文件职责

| 文件 | 职责 |
| --- | --- |
| `scripts/ci-loop.config.json` | 触发条件、轮询间隔、超时、重试上限、通知开关与安全边界常量 |
| `scripts/ci-loop.mjs` | CLI 入口：`start` / `poll` / `status` |
| `scripts/ci-loop/config.mjs` | 配置加载、`.env` / `.env.local` 读取、凭据校验、带退避重试的原生 `fetch` |
| `scripts/ci-loop/state.mjs` | `active.json` / `stopped.json` / `green.json` / `events.ndjson` / `latest.md` 读写与 webhook 通知 |
| `scripts/ci-loop/report.mjs` | `<sha>/failure.json` 与 `<sha>/summary.md` 诊断报告读写 |
| `scripts/ci-loop/git.mjs` | git 只读查询、代码指纹与普通 fast-forward 推送封装 |
| `scripts/ci-loop/github.mjs` | GitHub Actions REST 查询（`CI` workflow run / jobs / logs）、日志片段提取、中文根因提示 |
| `scripts/ci-loop/vercel.mjs` | Vercel REST 部署查询、部署事件/构建日志提取、显式部署钩子 |
| `scripts/ci-loop/poll.mjs` | 单次轮询、全绿判定与失败处理（上限/拍板/重复失败/超时停止条件） |
| `scripts/ci-loop/orchestrate.mjs` | `start` 编排与 `status` 机读输出 |
| `.githooks/post-commit` | 提交后触发脚本（Windows Git Bash 兼容，后台启动不阻塞提交 shell） |

所有新增源码文件 ≤ 200 行，仅使用 Node 原生 `fetch` 与标准库（`node:fs/promises`、`node:path`、`node:child_process`、`node:crypto`、`node:url`），**零新增 npm 依赖**，不改动 `Cargo.toml` / `Cargo.lock`。报告目录 `reports/ci-loop/` 已在 `.gitignore` 中，不污染工作区。

## 2. 触发条件与推送

钩子启用命令（本机仓库已执行，仅写仓库本地配置 `core.hooksPath`，不改全局 git 配置）：

```bash
git config core.hooksPath .githooks
git config --get core.hooksPath   # → .githooks
```

在 `main` 分支提交后，`.githooks/post-commit` 依次做以下过滤，任一命中即静默退出（`exit 0`，不影响提交结果）：

- merge / rebase / cherry-pick 进行中（`MERGE_HEAD`、`rebase-merge`、`rebase-apply`、`CHERRY_PICK_HEAD`）——实测 git 自身在这些操作中并不调用 `post-commit`，该分支属额外防御
- 环境变量 `CI_LOOP_ENABLED=0`
- 提交信息包含 `[ci-loop skip]`
- 当前分支不是 `main`

通过后清除 `GIT_DIR` / `GIT_WORK_TREE` / `GIT_INDEX_FILE`，后台启动 `node scripts/ci-loop.mjs start`（`nohup … >> reports/ci-loop/daemon.log 2>&1 </dev/null &` + `disown`）。编排层随后：

1. 校验配置与凭据（缺失即外部阻塞停机）；
2. 校验分支为 `main` 且工作区干净（有未提交改动 → `stopped.json`，category=`local`）；
3. 执行普通 `git push origin main`（**禁止任何 force 参数**，被拒视为远端分支非快进漂移并停止）；
4. 若配置 `VERCEL_DEPLOY_HOOK_URL`，额外显式 POST 一次部署钩子（地址不写入日志与报告）；
5. 进入持续轮询（默认 30 秒一次），直到全绿、失败待修、停机或 60 分钟超时。

## 3. 凭据配置

凭据从环境变量或仓库根目录 `.env` / `.env.local`（均已 gitignored，**不入库**）读取，优先级 `process.env > .env.local > .env`：

```dotenv
GITHUB_TOKEN=ghp_xxx            # 必需：读取 GitHub Actions runs / jobs / logs
VERCEL_TOKEN=xxx                # 必需：读取 Vercel deployments / events
VERCEL_PROJECT_ID=prj_xxx       # 必需：Vercel 项目 ID（项目与仓库 Git 已关联）
VERCEL_TEAM_ID=team_xxx         # 可选：团队项目需填写
VERCEL_DEPLOY_HOOK_URL=https://api.vercel.com/v1/integrations/deploy/...  # 可选
CI_LOOP_WEBHOOK_URL=https://... # 可选：通知回调；非空即自动启用 webhook
CI_LOOP_WEBHOOK_ENABLED=0       # 可选：显式关闭 webhook（即使已设置 URL）
```

缺任一必需凭据时立即写 `stopped.json`（`category: external`，`blockers` 列明缺项）并停止：**不匿名访问、不伪造结果**。401 / 403 / 429 / 网络不可达 / 项目未关联 / 推送被拒均按外部阻塞停机。

## 4. 监控、失败诊断与重试上限

- 默认每 **30 秒**（`pollIntervalMs`）并行查询：
  - GitHub：`GET /repos/sutchan/antigravity-cn/actions/runs?head_sha=<sha>`（取 `name === "CI"` 的最新 run），
  - Vercel：`GET /v2/deployments?projectId=<id>`（取与当前 commit SHA 匹配的最新部署）。
- **仅当** GitHub `status === 'completed'` 且 `conclusion === 'success'` **并且** Vercel `state === 'READY'` 时写 `green.json`；GitHub 已绿但 `deploymentGraceMs`（默认 10 分钟）内无对应部署，判 `PROJECT_NOT_LINKED` 外部阻塞。
- GitHub 失败诊断：`GET /actions/runs/{id}/jobs`（失败 job 与失败 step）→ 对最多 3 个失败 job 取 `GET /actions/jobs/{id}/logs`，按 Rust / cargo 输出特征抽取错误片段（`error`、`FAILED`、`panicked`、`Diff in`、`warning:`、`could not compile` 等），产出中文 `root_cause_hint` 与 `needsDecision`。
- Vercel 失败诊断：若为 `ERROR` / `CANCELED`，取 `GET /v2/deployments/{id}/events`（404 时回退 `/build-logs`），抽取错误片段并给出根因提示。`scripts/ci-loop/vercel.mjs` 的 `getDeployment`（`/v13/deployments/{id}`）为保留的人工复核函数，轮询流程不调用。
- 失败写入 `reports/ci-loop/<sha>/failure.json` 与 `<sha>/summary.md`。
- 每个修复周期最多 **3 次自动修正**（`maxFixRounds`）；轮次、起始时间、失败指纹在修复周期的后续提交间继承，跨提交累计生效。
- API 网络错误与 5xx 最多重试 **2 次**并指数退避（`1000 ms` 起）；401 / 403 / 429 不重试，直接停机。
- 环境变量覆盖后仍保持同一判定逻辑，便于本地 mock 验证（见 §9）。

### 4.1 `hintFromFailure` 规则（GitHub 侧，按命中顺序）

先判定三条「需用户拍板」规则（只匹配日志正文，避免把 `ci.yml` 中「版本一致性、词库校验、边界静态审计与全量测试」这类**步骤名**误判为版本门禁），再判定可自动修复的启发式规则：

| 命中特征 | root_cause_hint | needsDecision |
| --- | --- | --- |
| `failed to select a version` / `could not download` / `crates.io` / `the lock file` / `needs to be updated but --locked` / `no matching package named` / `failed to load source for dependency` / `could not compile … (registry` / `ERESOLVE` | 依赖解析失败或 `Cargo.lock` 与 `Cargo.toml` 不一致，涉及依赖升级/锁定变更 | `true` |
| `check-version` / `版本一致性检查失败` / `Cargo.toml version 与 VERSION` / `版本徽章未同步` / `CLI 版本示例未同步` / `当前状态标题未标注` / `VERSION 不是合法语义版本` / `toolVersion` | 版本一致性门禁未通过，改版本号属发布决策 | `true` |
| `release.yml` / `release workflow` / `Resource not accessible` / `refusing to allow` / `protected branch` / `tag protection` / `softprops/action-gh-release` | 发布/标签/权限问题，需人工在 GitHub 侧处理 | `true` |
| `cargo fmt` / `rustfmt` / `Diff in ` | 代码格式不符，运行 `cargo fmt --all` 后重跑 | `false` |
| `cargo clippy` / `clippy::` / `this lint` / `deny(warnings)` / `-D warnings` | 按 clippy 输出最小修复，不得批量 `#[allow]` 屏蔽 | `false` |
| `error[E….` / `error: could not compile` | Rust 编译失败，按错误定位修复 | `false` |
| `test result: FAILED` / `panicked at` / `failures:` / `assertion … failed` / `left: … right:` | 按失败用例修源码或测试（基线 15 文件 / 72 用例） | `false` |
| `build-patch` / `build_patch` / `补丁构建验证` / `合成夹具` / `patchedSha256` / `minimal:` | 补丁构建验证失败，定位 asar 打包/注入锚点/生命周期 | `false` |
| 以上均未命中 | 依据 `log_excerpt` 与失败步骤定位排查 | `false` |

### 4.2 `hintFromVercelLogs` 规则（Vercel 侧，按命中顺序）

| 命中特征 | root_cause_hint | needsDecision |
| --- | --- | --- |
| `outputDirectory` / `no output` / `output directory` / `_BUILD_OUTPUT` | 输出目录缺失或与 `vercel.json` 的 `outputDirectory`（`landing`）不一致 | `false` |
| `Project not found` / `Not Found` / `404` / `not_linked` / `Invalid projectId` / `projectId` | 项目未关联或 projectId 无效，需人工在 Vercel 控制台确认 | `true` |
| `Invalid vercel.json` / `invalid JSON` / `cleanUrls` / `headers` / `Content-Security-Policy` / `configuration` | `vercel.json` 配置错误，禁止放宽 CSP / `X-Frame-Options` | `false` |
| `build failed` / `Compilation` / `SyntaxError` / `exceeded` / `timed out` / `Error: ` | 静态落地页构建或部署失败，按日志修 `landing/` 或响应头配置 | `false` |

## 5. 停止条件

写 `reports/ci-loop/stopped.json` 并结束，**绝不继续改代码**：

| category | 触发条件 |
| --- | --- |
| `limit` | 达到 3 次自动修正上限（`maxFixRounds`，跨提交累计） |
| `duplicate` | 连续 2 次相同失败签名且工作区代码指纹（`git status --porcelain` + `git diff` 的 SHA-256 前 16 位）未变化 |
| `timeout` | 总时长超过 60 分钟（`timeoutMs`） |
| `external` | 缺凭据 / token 失效（401）/ 权限不足或额度用尽（403、`x-ratelimit-remaining: 0`）/ 429 / 网络不可达或超时 / Vercel 项目未关联（`PROJECT_NOT_LINKED`）/ 推送被拒（远端分支漂移，禁止 force） |
| `decision` | 失败命中「需用户拍板」规则（依赖升级、版本号一致性、发布/标签/权限、Vercel 项目未关联日志） |
| `local` | 当前分支非 `main` / 工作区有未提交改动 |

## 6. 日志、状态与通知

- `reports/ci-loop/active.json`：`status`（`pending|monitoring|fixing|green|stopped`）、`round`、`sha`、`startedAt`、`updatedAt`、`blockers`、`lastFailure{signature,fingerprint}`、`consecutiveIdenticalFailures`。
- `reports/ci-loop/stopped.json`：`category` / `reason` / `blockers` / `details` / `version`。
- `reports/ci-loop/green.json`：全绿时的 GitHub run 与 Vercel 部署摘要。
- `reports/ci-loop/events.ndjson`：append-only，每行 `timestamp` / `round` / `sha` / `event` / `result` / `reason` / `files`。
- `reports/ci-loop/latest.md`：人类可读滚动摘要（状态、轮次、阻塞项、最近 12 条事件）。
- `reports/ci-loop/<sha>/failure.json`：`timestamp` / `sha` / `round` / `source`（`github` | `vercel`）/ `reason` / `signature` / `failedJobs` / `failedSteps` / `log_excerpt` / `root_cause_hint` / `needsDecision` / `failures[]` / `fixRoundFile`。
- `reports/ci-loop/<sha>/summary.md`：人类可读诊断与修正代理协议。
- `reports/ci-loop/<sha>/fix-round-N.md`：由修正代理写入改动与理由，编排层不代写。
- `reports/ci-loop/daemon.log`：后台进程输出（`*.log` 已 gitignored）。
- 可选 `CI_LOOP_WEBHOOK_URL`：非空即在状态变更（`green` / `stopped`）时 POST JSON；`CI_LOOP_WEBHOOK_ENABLED=0` 显式关闭；**webhook 地址与 token 不写入任何报告、事件或日志**。

## 7. 手工命令

```bash
node scripts/ci-loop.mjs status   # 机读 JSON：状态、轮次、failureFile、summaryFile、fixRoundFile、nextAction
node scripts/ci-loop.mjs poll     # 单次轮询（不阻塞），输出 JSON 结果
node scripts/ci-loop.mjs start    # 推送 origin main 并持续监控（通常由 post-commit 后台触发）
CI_LOOP_ENABLED=0 git commit -m "chore: xxx [ci-loop skip]"   # 单次跳过（两种方式任一即可）
```

`status` 输出示例（失败待修时，本地 mock 实测节选）：

```json
{
  "status": "fixing",
  "sha": "306b9acf…",
  "round": 1,
  "startedAt": "…",
  "updatedAt": "…",
  "blockers": [],
  "failureFile": "reports/ci-loop/306b9acf…/failure.json",
  "summaryFile": "reports/ci-loop/306b9acf…/summary.md",
  "fixRoundFile": "reports/ci-loop/306b9acf…/fix-round-1.md",
  "stoppedFile": null,
  "greenFile": null,
  "failure": {
    "source": "github",
    "reason": "GitHub Actions「CI」失败：版本一致性、词库校验、边界静态审计与全量测试；Vercel 部署失败：state=ERROR, deployment=dpl_…",
    "rootCauseHint": "cargo test 未通过：按失败用例的断言与 stdout 修复源码或测试（基线为 15 个集成测试文件 / 72 用例全绿）。"
  },
  "nextAction": "read_failure_report",
  "config": { "pollIntervalMs": 30000, "timeoutMs": 3600000, "maxFixRounds": 3, "identicalFailureStopCount": 2, "deploymentGraceMs": 600000 }
}
```

## 8. CodeBuddy 自动化代理衔接协议

1. 定时或事件触发执行 `node scripts/ci-loop.mjs status`（stdout 为纯 JSON）。
2. `status === "fixing"` 或 `nextAction === "read_failure_report"`：按 `failureFile` 读诊断，结合 `summaryFile` 与 `failure.rootCauseHint` 定位；双链路均失败时以 `failures[]` 对应条目为准（`failure.source` 为主链路）。
3. `failure.needsDecision === true`，或 `status === "stopped"`：读 `stopped.json` 的 `category` / `blockers` / `reason`，向用户报告并等待拍板，**不得自行绕过**。
4. 仅修改必要源码（`src/`、`tests/`、`runtime/`、`locales/`、`landing/`、`docs/`），本地复跑门禁：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline --locked`、`cargo run --offline --locked -- build-patch`。
5. 在 `fixRoundFile` 写明改动文件与理由后提交到 `main`；post-commit 自动触发下一轮并继承轮次与起始时间（上限 3 轮、总时长 60 分钟）。
6. 全绿后 `status` 返回 `green` 与 `greenFile`，流程结束。

## 9. 本地验证 override（仅测试用途）

`scripts/ci-loop/config.mjs` 的 `loadConfig` 支持以下 13 项环境变量覆盖，用于本地 mock HTTP server 与 `.tmp/` 报告目录验证各停机分支；**不得写入 `.env` 指向非官方地址**。

| 环境变量 | 作用 |
| --- | --- |
| `CI_LOOP_ENABLED` | `0` 禁用整个机制（含 post-commit 与 CLI） |
| `CI_LOOP_REPORTS_DIR` | 报告输出目录（默认 `reports/ci-loop`） |
| `CI_LOOP_GITHUB_API_BASE` | GitHub REST 基地址（默认 `https://api.github.com`） |
| `CI_LOOP_VERCEL_API_BASE` | Vercel REST 基地址（默认 `https://api.vercel.com`） |
| `CI_LOOP_POLL_INTERVAL_MS` | 轮询间隔（默认 30000） |
| `CI_LOOP_TIMEOUT_MS` | 总时长上限（默认 3600000） |
| `CI_LOOP_DEPLOYMENT_GRACE_MS` | GitHub 已绿后等待 Vercel 部署的宽限期（默认 600000） |
| `CI_LOOP_MAX_FIX_ROUNDS` | 自动修正轮次上限（默认 3） |
| `CI_LOOP_MAX_API_RETRIES` | API 网络错误 / 5xx 重试次数（默认 2） |
| `CI_LOOP_API_RETRY_BASE_MS` | 退避重试基数（默认 1000） |
| `CI_LOOP_API_TIMEOUT_MS` | 单次 API 请求超时（默认 20000） |
| `CI_LOOP_IDENTICAL_FAILURE_STOP_COUNT` | 相同失败且无代码改动的停机阈值（默认 2） |
| `CI_LOOP_WEBHOOK_ENABLED` | `0` 显式关闭 webhook（默认启用，实际发送以 `CI_LOOP_WEBHOOK_URL` 非空为前提） |

本地 mock 验证分支与实测结果见 `docs/STATE.md` §4.3（缺凭据、全绿、失败诊断、重复失败、修正上限、禁用模式与规则矩阵；验证后 `.tmp/` 临时文件已清理）。

## 10. 安全红线

- 不自动打标签、不发 Release、不升产品版本、不改版本号展示槽位（`VERSION` / `Cargo.toml` / README 徽章 / 文档版本槽位）。
- 不修改 `.github/workflows/*`、`.githooks/*`；不改动 `Cargo.toml` / `Cargo.lock` 依赖；`scripts/ci-loop.config.json` 的 `safety` 五项（`autoTag`/`autoRelease`/`autoEditWorkflow`/`autoEditHooks`/`autoUpgradeDependencies`）恒为 `false`，`trigger.allowForcePush` 恒为 `false`（开启即校验失败停机）。
- 禁止 force push；推送只允许普通 `git push origin main`（非快进即停机）。
- 不写入、不回显任何 token / webhook 地址；凭据只从 `process.env` / `.env.local` / `.env` 读取，`.env*` 与 `/reports/ci-loop/` 均在 `.gitignore` 中。
- 不改动真实 Antigravity 安装目录、用户数据与任何本机应用文件。
- 本地 mock 验证一律使用 `.tmp/` 下的临时报告目录与本地 HTTP 服务，验证结束即删除临时文件。
