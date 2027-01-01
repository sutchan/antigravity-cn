#!/usr/bin/env node
// 官方新版本跟随检查（T-M5-01 轻量通道）
// 读取 manifests/baseline-*.json 的 appVersion 作为当前适配基线，
// 抓取 antigravity.google 下载页的 data-hub-latest-version 作为官方最新版，
// 两者一致即视为「无需跟随」。用法：
//   node scripts/check-official-version.mjs [--json] [--url <url>]
import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '..');
const DOWNLOAD_URL = 'https://antigravity.google/download';
const UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) agcn-official-version-check';

function parseArgs(argv) {
  const opts = { json: false, url: DOWNLOAD_URL };
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--json') opts.json = true;
    else if (argv[i] === '--url' && argv[i + 1]) {
      opts.url = argv[i + 1];
      i += 1;
    }
  }
  return opts;
}

function readBaseline() {
  const dir = path.join(ROOT, 'manifests');
  const files = fs
    .readdirSync(dir)
    .filter((f) => /^baseline-.*\.json$/.test(f))
    .sort();
  if (files.length === 0) throw new Error('manifests/baseline-*.json 未找到');
  const file = path.join(dir, files[files.length - 1]);
  const data = JSON.parse(fs.readFileSync(file, 'utf8'));
  if (!data.appVersion) throw new Error(`${files.at(-1)} 缺少 appVersion`);
  return { file: path.relative(ROOT, file), baselineId: data.baselineId, appVersion: data.appVersion };
}

function extractLatest(html) {
  const chip = html.match(/data-hub-latest-version[^>]*>\s*v?(\d+\.\d+\.\d+)/i);
  if (chip) return chip[1];
  const any = html.match(/\bv(2\.\d{1,3}\.\d{1,3})\b/);
  return any ? any[1] : null;
}

async function fetchHtml(url) {
  const res = await fetch(url, { headers: { 'User-Agent': UA }, redirect: 'follow' });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.text();
}

const opts = parseArgs(process.argv.slice(2));
let baseline;
try {
  baseline = readBaseline();
} catch (error) {
  console.error(`基线读取失败：${error.message}`);
  process.exit(2);
}

let latest = null;
let fetchError = null;
try {
  latest = extractLatest(await fetchHtml(opts.url));
} catch (error) {
  fetchError = error.message;
}
if (!latest && !fetchError) fetchError = '页面未找到 data-hub-latest-version';

const same = Boolean(latest) && latest === baseline.appVersion;
const result = {
  baselineId: baseline.baselineId,
  manifest: baseline.file,
  baselineVersion: baseline.appVersion,
  latestVersion: latest,
  status: fetchError ? 'fetch-failed' : same ? 'up-to-date' : 'newer-available',
  source: opts.url,
  error: fetchError,
};

if (opts.json) {
  console.log(JSON.stringify(result, null, 2));
} else if (fetchError) {
  console.log(`官方版本查询失败：${fetchError}（来源 ${opts.url}）`);
} else if (same) {
  console.log(`官方最新版 v${latest} 与适配基线 ${baseline.baselineId} 一致（v${baseline.appVersion}），无需跟随。`);
} else {
  console.log(`发现官方新版本 v${latest}（基线 v${baseline.appVersion}）：`);
  console.log('  1) 按 docs/testing.md §2.10 在隔离沙箱取官方 en.json / zh-CN.json');
  console.log('  2) agcn check-official --official-en ... --official-zh ... 核对漂移');
  console.log('  3) 新增 manifests/baseline-<ver>.json 与锚点适配后重新跑门禁');
}

process.exit(fetchError ? 2 : same ? 0 : 1);
