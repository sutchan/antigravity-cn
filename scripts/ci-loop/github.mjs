/**
 * GitHub Actions REST 客户端：查询指定 SHA 的 CI workflow run、失败 job/step 与日志片段
 * path: scripts/ci-loop/github.mjs
 * version: 2.0.2
 */
import { fetchWithRetry, BLOCKER_CODES, ExternalBlocker } from './config.mjs';

const GH_ACCEPT = 'application/vnd.github+json';
const BAD = new Set(['failure', 'timed_out', 'cancelled', 'startup_failure']);

function headers(config) {
  return {
    Accept: GH_ACCEPT,
    Authorization: `Bearer ${config.credentials.githubToken}`,
    'X-GitHub-Api-Version': '2022-11-28',
  };
}

function requestOpts(config, label, extra = {}) {
  return {
    retries: config.maxApiRetries,
    baseMs: config.apiRetryBaseMs,
    timeoutMs: config.apiTimeoutMs,
    label,
    ...extra,
  };
}

/** 查询 head_sha 对应的 CI workflow run（同工作流取最新一条，未创建返回 null） */
export async function findCheckRun(config, sha) {
  const url = `${config.githubApiBase}/repos/${config.owner}/${config.repo}/actions/runs?head_sha=${encodeURIComponent(sha)}&per_page=30`;
  const res = await fetchWithRetry(url, { ...requestOpts(config, 'GitHub Actions runs'), headers: headers(config) });
  const data = await res.json();
  const runs = Array.isArray(data.workflow_runs) ? data.workflow_runs : [];
  const run = runs
    .filter((r) => r.name === config.workflow)
    .sort((a, b) => String(b.created_at).localeCompare(String(a.created_at)))[0];
  if (!run) return null;
  return {
    id: run.id,
    name: run.name,
    status: run.status,
    conclusion: run.conclusion,
    htmlUrl: run.html_url,
    headSha: run.head_sha,
    createdAt: run.created_at,
    updatedAt: run.updated_at,
    event: run.event,
  };
}

/** 拉取 run 的全部 job（含 steps）并筛选失败项 */
export async function getRunJobs(config, runId) {
  const url = `${config.githubApiBase}/repos/${config.owner}/${config.repo}/actions/runs/${runId}/jobs?per_page=100`;
  const res = await fetchWithRetry(url, { ...requestOpts(config, 'GitHub Actions jobs'), headers: headers(config) });
  const data = await res.json();
  const jobs = Array.isArray(data.jobs) ? data.jobs : [];
  const broken = jobs.filter((j) => BAD.has(j.conclusion));
  const failedJobs = broken.map((j) => ({
    id: j.id,
    name: j.name,
    conclusion: j.conclusion,
    htmlUrl: j.html_url,
    startedAt: j.started_at,
    completedAt: j.completed_at,
  }));
  const failedSteps = broken.flatMap((j) => (j.steps || [])
    .filter((s) => BAD.has(s.conclusion))
    .map((s) => ({ job: j.name, number: s.number, name: s.name, conclusion: s.conclusion })));
  return { jobs, failedJobs, failedSteps };
}

/** 拉取失败 job 的纯文本日志 */
export async function getJobLogs(config, jobId) {
  const url = `${config.githubApiBase}/repos/${config.owner}/${config.repo}/actions/jobs/${jobId}/logs`;
  const res = await fetchWithRetry(url, {
    ...requestOpts(config, 'GitHub Actions logs'),
    headers: { ...headers(config), Accept: 'text/plain' },
  });
  return res.text();
}

/** 从日志中优先抽取错误行及其上下文（Rust / cargo 输出特征），控制片段长度 */
export function extractLogExcerpt(text, maxLines = 60) {
  const lines = String(text || '').split(/\r?\n/);
  const hit = lines.map((line, i) => ({ line, i }))
    .filter(({ line }) => /error|failed|FAILED|panicked|✗|fatal|Diff in |warning:|assertion|could not compile|failures:|mismatch|not equal/i.test(line));
  const picked = new Set();
  for (const { i } of hit.slice(-12)) {
    for (let j = Math.max(0, i - 2); j <= Math.min(lines.length - 1, i + 2); j++) picked.add(j);
  }
  if (picked.size === 0) {
    for (let i = Math.max(0, lines.length - maxLines); i < lines.length; i++) picked.add(i);
  }
  const indices = [...picked].sort((a, b) => a - b).slice(-maxLines);
  return indices.map((i) => lines[i]).join('\n').trim();
}

/** 基于失败步骤与日志给出中文根因提示与是否需要用户拍板（规则面向本 Rust 项目） */
export function hintFromFailure(failedSteps, excerpt) {
  const log = String(excerpt || '');
  const stepText = failedSteps.map((s) => s.name).join(' ');
  const text = `${stepText}\n${log}`;
  // 需拍板规则只匹配日志正文：ci.yml 步骤名含「版本一致性」字样，按步骤名匹配会把测试失败误判为版本门禁
  const decisionRules = [
    [/failed to select a version|could not download|crates\.io index|could not compile .*\(registry|the lock file|needs to be updated but --locked|no matching package named|failed to load source for dependency|failed to get .* as a dependency|ERESOLVE/i,
      '依赖解析失败或 Cargo.lock 与 Cargo.toml 不一致（--locked 拒绝自动改写锁文件），涉及依赖升级/锁定变更，需用户拍板，禁止自动修正。'],
    [/check-version|版本一致性检查失败|Cargo\.toml version 与 VERSION|版本徽章未同步|CLI 版本示例未同步|当前状态标题未标注|VERSION 不是合法语义版本|toolVersion/i,
      '版本一致性门禁未通过（VERSION / Cargo.toml / README 徽章 / 文档版本槽位不同步）；改动版本号属发布决策，需用户拍板，禁止自动修正。'],
    [/release\.yml|release workflow|Resource not accessible|refusing to allow|tag protection|protected branch|softprops\/action-gh-release/i,
      '发布/标签/仓库权限相关失败（release.yml、标签保护或 Resource not accessible）；需人工在 GitHub 侧处理，代理不得修改工作流或标签。'],
  ];
  for (const [re, hint] of decisionRules) {
    if (re.test(log)) return { rootCauseHint: hint, needsDecision: true };
  }
  const rules = [
    [/cargo fmt|rustfmt|Diff in /, '代码格式不符合 rustfmt 规范：本地运行 `cargo fmt --all` 后重跑门禁再提交。', false],
    [/cargo clippy|clippy::|this lint|deny\(warnings\)|-D warnings/, 'cargo clippy 在 `-D warnings` 下报出告警/错误：按 clippy 输出做最小修复（不得批量 #[allow] 屏蔽）。', false],
    [/error\[E\d+\]|error: could not compile/, 'Rust 编译失败：按 `error[E....]` 的定位信息修复源码后重跑本地门禁。', false],
    [/test result: FAILED|panicked at|failures:|assertion .*failed|left: .*right:/, 'cargo test 未通过：按失败用例的断言与 stdout 修复源码或测试（基线为 13 个集成测试文件 / 62 用例全绿）。', false],
    [/build-patch|build_patch|补丁构建验证|合成夹具|patchedSha256|minimal:/, '补丁构建验证失败（minimal/full 合成夹具或安装生命周期）：按日志定位 asar 打包、注入锚点或生命周期逻辑问题。', false],
  ];
  for (const [re, hint, needsDecision] of rules) {
    if (re.test(text)) return { rootCauseHint: hint, needsDecision };
  }
  return {
    rootCauseHint: '请依据 log_excerpt 与失败步骤定位根因；若涉及依赖升级、版本号变更或工作流/权限调整，须停下等待用户拍板。',
    needsDecision: false,
  };
}

/** 采集完整的 GitHub 失败诊断；无失败 run 返回 null */
export async function diagnoseGithub(config, sha) {
  const run = await findCheckRun(config, sha);
  if (!run || run.status !== 'completed' || run.conclusion === 'success') return null;
  const { failedJobs, failedSteps } = await getRunJobs(config, run.id);
  const chunks = [];
  for (const job of failedJobs.slice(0, 3)) {
    const log = await getJobLogs(config, job.id).catch((e) => `[日志获取失败] ${e.message}`);
    chunks.push(`### job: ${job.name}\n${extractLogExcerpt(log)}`);
  }
  const logExcerpt = chunks.join('\n\n').slice(0, 12000);
  const { rootCauseHint, needsDecision } = hintFromFailure(failedSteps, logExcerpt);
  const stepNames = failedSteps.map((s) => s.name).join(' / ') || failedJobs.map((j) => j.name).join(' / ') || '未知步骤';
  const reason = `GitHub Actions「${config.workflow}」失败：${stepNames}`;
  const signature = `github:${run.conclusion}:${stepNames}:${rootCauseHint}`;
  return {
    source: 'github',
    runId: run.id,
    htmlUrl: run.htmlUrl,
    failedJobs,
    failedSteps,
    logExcerpt,
    rootCauseHint,
    needsDecision,
    reason,
    signature,
  };
}

/** 归一化 GitHub 401 等外部阻塞错误，保持原始错误码并给出中文提示 */
export function normalizeGithubError(error) {
  if (error instanceof ExternalBlocker && error.code === BLOCKER_CODES.AUTH_INVALID) {
    return new ExternalBlocker(BLOCKER_CODES.AUTH_INVALID, 'GITHUB_TOKEN 失效或权限不足（401），请更新凭据后重试', error.details);
  }
  return error;
}
