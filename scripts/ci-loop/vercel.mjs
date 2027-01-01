/**
 * Vercel REST 客户端：查询 commit 对应部署、部署事件/构建日志与显式部署钩子（落地页 landing/）
 * path: scripts/ci-loop/vercel.mjs
 * version: 2.0.2
 */
import { fetchWithRetry, BLOCKER_CODES, ExternalBlocker } from './config.mjs';

const READY_STATES = new Set(['READY']);
const FAIL_STATES = new Set(['ERROR', 'CANCELED']);

function headers(config) {
  return { Authorization: `Bearer ${config.credentials.vercelToken}` };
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

function projectQuery(config) {
  const params = new URLSearchParams({ projectId: config.credentials.vercelProjectId, limit: '20' });
  if (config.credentials.vercelTeamId) params.set('teamId', config.credentials.vercelTeamId);
  return params.toString();
}

/** 归一化 Vercel 部署字段（v2 与 v13 响应字段差异） */
function normalize(d) {
  return {
    id: d.uid || d.id,
    state: d.state || d.readyState || '',
    readyState: d.readyState || '',
    url: d.url || '',
    target: d.target || '',
    createdAt: d.createdAt || d.created || '',
    gitSha: d.git?.sha || d.sha || '',
    projectId: d.projectId || '',
  };
}

/** 查询项目部署列表中与当前 commit SHA 匹配的部署（取最新一条） */
export async function findDeployment(config, sha) {
  const url = `${config.vercelApiBase}/v2/deployments?${projectQuery(config)}`;
  const res = await fetchWithRetry(url, {
    ...requestOpts(config, 'Vercel deployments'),
    headers: headers(config),
  });
  const data = await res.json();
  const list = Array.isArray(data) ? data : (data.deployments || []);
  const matched = list
    .map(normalize)
    .filter((d) => d.gitSha === sha || d.gitSha === sha.slice(0, 7))
    .sort((a, b) => String(b.createdAt).localeCompare(String(a.createdAt)));
  return matched[0] || null;
}

/** 通过 /v13/deployments/{id} 复核单个部署的实时状态（人工复核用，轮询流程不调用） */
export async function getDeployment(config, id) {
  const url = `${config.vercelApiBase}/v13/deployments/${encodeURIComponent(id)}`;
  const res = await fetchWithRetry(url, {
    ...requestOpts(config, 'Vercel deployment'),
    headers: headers(config),
  });
  return normalize(await res.json());
}

/** 读取部署事件/构建日志：优先 /v2/deployments/{id}/events，回退 build-logs */
export async function getDeploymentLogs(config, id) {
  const base = `${config.vercelApiBase}/v2/deployments/${encodeURIComponent(id)}`;
  for (const suffix of ['/events', '/build-logs']) {
    try {
      const res = await fetchWithRetry(`${base}${suffix}`, {
        ...requestOpts(config, `Vercel ${suffix}`),
        headers: headers(config),
      });
      const data = await res.json().catch(() => ({}));
      const rows = Array.isArray(data) ? data : (data.events || data.logs || []);
      const text = rows.map((r) => {
        if (typeof r === 'string') return r;
        const level = r.level ? `[${r.level}] ` : '';
        return `${r.createdAt ? `${r.createdAt} ` : ''}${level}${r.text || r.message || ''}`;
      }).filter(Boolean).join('\n');
      return { text, endpoint: suffix };
    } catch (e) {
      // 404 表示端点不存在，尝试下一端点；401/403/429/网络错误直接上抛为外部阻塞
      if (e instanceof ExternalBlocker && e.details?.status === 404) continue;
      throw e;
    }
  }
  return { text: '', endpoint: 'none' };
}

/** 从事件文本中提取错误相关片段 */
export function extractVercelExcerpt(text, maxLines = 60) {
  const lines = String(text || '').split(/\r?\n/);
  const hit = lines.filter((l) => /error|failed|✗|fatal|build failed|exceeded|not found|invalid/i.test(l));
  const pool = hit.length > 0 ? hit : lines;
  return pool.slice(-maxLines).join('\n').trim();
}

/** 根据部署状态与日志给出中文根因提示（规则面向 landing/ 静态页 + vercel.json 配置） */
export function hintFromVercelLogs(state, excerpt) {
  const text = `${state}\n${excerpt}`;
  const rules = [
    [/outputDirectory|no output|_BUILD_OUTPUT|output directory/i,
      'Vercel 输出目录缺失或与 vercel.json 的 outputDirectory（landing）不一致，请核对 vercel.json 与 landing/ 静态页目录。', false],
    [/Project not found|Not Found|404|not_linked|Invalid projectId|projectId/i,
      'Vercel 项目未关联或部署 ID / projectId 无效，需人工在 Vercel 控制台确认项目与仓库的 Git 关联。', true],
    [/Invalid vercel\.json|invalid JSON|cleanUrls|headers|Content-Security-Policy|configuration/i,
      'vercel.json 配置错误（输出目录、cleanUrls 或安全响应头），按日志最小修正，禁止放宽 CSP / X-Frame-Options。', false],
    [/build failed|Compilation|SyntaxError|exceeded|timed out|Error: /i,
      'Vercel 静态落地页构建或部署失败，按日志片段修复 landing/（index.html / styles.css / app.js）或响应头配置。', false],
  ];
  for (const [re, hint, needsDecision] of rules) {
    if (re.test(text)) return { rootCauseHint: hint, needsDecision };
  }
  return {
    rootCauseHint: '请依据 Vercel 部署事件/构建日志片段定位失败原因；若为项目未关联需人工在 Vercel 控制台处理。',
    needsDecision: false,
  };
}

/** 采集 Vercel 失败诊断；无失败部署返回 null */
export async function diagnoseVercel(config, sha) {
  const dep = await findDeployment(config, sha);
  if (!dep || !FAIL_STATES.has(dep.state)) return null;
  const { text, endpoint } = await getDeploymentLogs(config, dep.id);
  const logExcerpt = extractVercelExcerpt(text).slice(0, 12000);
  const { rootCauseHint, needsDecision } = hintFromVercelLogs(dep.state, logExcerpt);
  const reason = `Vercel 部署失败：state=${dep.state}, deployment=${dep.id}`;
  const signature = `vercel:${dep.state}:${rootCauseHint}`;
  return {
    source: 'vercel',
    deploymentId: dep.id,
    url: dep.url,
    endpoint,
    failedJobs: [{ name: `Vercel deployment ${dep.id}`, conclusion: dep.state }],
    failedSteps: [],
    logExcerpt,
    rootCauseHint,
    needsDecision,
    reason,
    signature,
  };
}

/** 若配置了 VERCEL_DEPLOY_HOOK_URL，则额外显式触发一次部署钩子（地址不写入日志与报告） */
export async function triggerDeployHook(config) {
  const url = config.credentials.deployHookUrl;
  if (!url) return false;
  await fetchWithRetry(url, {
    ...requestOpts(config, 'Vercel deploy hook', { retries: 0 }),
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: '{}',
  });
  return true;
}

export function isDeploymentReady(dep) {
  return Boolean(dep && (READY_STATES.has(dep.state) || READY_STATES.has(dep.readyState)));
}
