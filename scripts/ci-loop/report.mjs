/**
 * 失败诊断报告：<sha>/failure.json 与 <sha>/summary.md 读写（供修正代理与 IDE 自动化消费）
 * path: scripts/ci-loop/report.mjs
 * version: 2.0.2
 */
import { mkdir, writeFile, readFile } from 'node:fs/promises';
import { dirname } from 'node:path';
import { relPath } from './config.mjs';
import { nowIso } from './state.mjs';

const writeJson = async (file, data) => {
  await mkdir(dirname(file), { recursive: true });
  await writeFile(file, `${JSON.stringify(data, null, 2)}\n`, 'utf8');
};

const readJsonOrNull = async (file) => {
  try {
    return JSON.parse(await readFile(file, 'utf8'));
  } catch (e) {
    if (e.code === 'ENOENT') return null;
    throw e;
  }
};

/** 将单条失败诊断归一为报告字段（含 log_excerpt / root_cause_hint） */
function slimmer(f) {
  return {
    source: f.source,
    reason: f.reason,
    failedJobs: f.failedJobs || [],
    failedSteps: f.failedSteps || [],
    log_excerpt: f.logExcerpt || '',
    root_cause_hint: f.rootCauseHint || '',
    needsDecision: Boolean(f.needsDecision),
    signature: f.signature || '',
  };
}

/** 生成供修正代理阅读的 Markdown 摘要 */
function buildMarkdown(sha, round, reason, report, failures) {
  return [
    `# CI 失败诊断（SHA ${sha} · 第 ${round} 轮）`,
    '',
    `- 主要原因：${reason}`,
    `- 根因提示：${report.root_cause_hint}`,
    `- 是否需要用户拍板：${report.needsDecision ? '是（停止自动修正）' : '否'}`,
    `- 修正记录：\`${report.fixRoundFile}\`（请修正代理写入具体改动与理由）`,
    '',
    ...failures.flatMap((f, i) => [
      `## ${i + 1}. ${f.source}`,
      '',
      `- 原因：${f.reason}`,
      `- 失败 job：${(f.failedJobs || []).map((j) => j.name).join('、') || '无'}`,
      `- 失败 step：${(f.failedSteps || []).map((s) => s.name).join('、') || '无'}`,
      `- 根因提示：${f.rootCauseHint || '无'}`,
      '',
      '### log_excerpt',
      '',
      '```text',
      (f.logExcerpt || '(空)').slice(0, 6000),
      '```',
      '',
    ]),
    '## 修正代理协议',
    '',
    '1. 读取 `failure.json` 与本文，按 `root_cause_hint` 定位并仅修改必要源码（`src/`、`tests/`、`runtime/`、`locales/`、`landing/`）。',
    '2. 本地复跑门禁：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline --locked`、`cargo run --offline --locked -- build-patch`。',
    '3. 在 `fix-round-N.md` 写明改动文件与理由，提交到 `main` 触发下一轮（轮次跨提交累计，上限 3 轮）。',
    '4. 安全红线：不得修改 `VERSION`/`Cargo.toml` 版本与依赖、`.github/workflows/*`、`.githooks/*`；不得打标签、发 Release、force push；不得改动真实 Antigravity 安装目录。',
    '5. 若 `needsDecision` 为真或已写 `stopped.json`，立即停止并等待用户拍板，不得自行绕过。',
  ].join('\n') + '\n';
}

/** 写 <sha>/failure.json 与 summary.md；source 取主失败链路（github|vercel） */
export async function writeFailureReport(config, { sha, round, failures, reason }) {
  const dir = config.paths.runDir(sha);
  await mkdir(dir, { recursive: true });
  const primary = failures[0] || { source: 'github' };
  const report = {
    timestamp: nowIso(),
    sha,
    round,
    source: primary.source,
    reason,
    signature: failures.map((f) => f.signature).join(' + '),
    failedJobs: primary.failedJobs || [],
    failedSteps: primary.failedSteps || [],
    log_excerpt: primary.logExcerpt || '',
    root_cause_hint: primary.rootCauseHint || '',
    needsDecision: failures.some((f) => f.needsDecision),
    failures: failures.map(slimmer),
    fixRoundFile: `${sha}/fix-round-${round}.md`,
  };
  await writeJson(`${dir}/failure.json`, report);
  await writeFile(`${dir}/summary.md`, buildMarkdown(sha, round, reason, report, failures), 'utf8');
  return {
    report,
    files: [`${relPath(dir)}/failure.json`, `${relPath(dir)}/summary.md`],
  };
}

export async function readFailureReport(config, sha) {
  return sha ? readJsonOrNull(`${config.paths.runDir(sha)}/failure.json`) : null;
}
