#!/usr/bin/env node
// 官方新版本跟随检查（T-M5-01 轻量通道）
// 读取 manifests/baseline-*.json 的 appVersion 作为当前适配基线，
// 抓取 antigravity.google 下载页取官方最新版（下载链接里的 antigravity-hub/<版本>-<构建号>/），
// 两者一致即视为「无需跟随」。用法：
//   node scripts/check-official-version.mjs [--json] [--url <url>] [--html <file>] [--selftest]
//   --html     离线模式：从本地 HTML 文件解析，不发网络请求
//   --selftest 离线自检：用内嵌样例断言解析逻辑，不改任何文件
import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '..');
const DOWNLOAD_URL = 'https://antigravity.google/download';
const UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) agcn-official-version-check';

function parseArgs(argv) {
  const opts = { json: false, url: DOWNLOAD_URL, html: null, selftest: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === '--json') opts.json = true;
    else if (arg === '--selftest') opts.selftest = true;
    else if (arg === '--url' && argv[i + 1]) {
      opts.url = argv[i + 1];
      i += 1;
    } else if (arg === '--html' && argv[i + 1]) {
      opts.html = argv[i + 1];
      i += 1;
    }
  }
  return opts;
}

export function extractLatest(html) {
  // 1) 旧版页面的版本徽章（保留兼容）
  const chip = html.match(/data-hub-latest-version[^>]*>\s*v?(\d+\.\d+\.\d+)/i);
  if (chip) return chip[1];
  // 2) 现行页面：桌面版下载链接 /antigravity-hub/<版本>-<构建号>/，优先 windows-x64
  const win = html.match(/antigravity-hub\/(\d+\.\d+\.\d+)-\d+\/windows-x64\//i);
  if (win) return win[1];
  const anyHub = html.match(/antigravity-hub\/(\d+\.\d+\.\d+)-\d+\//i);
  if (anyHub) return anyHub[1];
  return null;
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

async function fetchHtml(url) {
  const res = await fetch(url, { headers: { 'User-Agent': UA }, redirect: 'follow' });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.text();
}

export function runSelftest() {
  const cases = [
    ['徽章优先', '<a data-hub-latest-version>v2.43.1</a><span>v2.9.0</span>', '2.43.1'],
    ['徽章带空白', '<a data-hub-latest-version>  v2.44.0</a>', '2.44.0'],
    [
      '下载链接取版本',
      '<a href="https://storage.googleapis.com/antigravity-public/antigravity-hub/2.45.0-4643/darwin-arm/Antigravity.dmg">x</a>',
      '2.45.0',
    ],
    [
      '优先 windows-x64',
      '<a href="https://x/antigravity-hub/2.46.0-1/darwin-arm/Antigravity.dmg">a</a><a href="https://x/antigravity-hub/2.46.1-2/windows-x64/Antigravity-x64.exe">b</a>',
      '2.46.1',
    ],
    [
      '不误取 IDE 版本',
      '<a href="https://edgedl.me.gvt1.com/edgedl/release2/j0qc3/antigravity/stable/2.10.0-564/darwin-arm/Antigravity%20IDE.dmg">ide</a><a href="https://x/antigravity-hub/2.43.1-77/windows-x64/Antigravity-x64.exe">hub</a>',
      '2.43.1',
    ],
    ['无版本号', '<html>nothing useful</html>', null],
  ];
  const failures = [];
  for (const [name, html, expected] of cases) {
    const actual = extractLatest(html);
    if (actual !== expected) failures.push(`${name}: 期望 ${expected}，实际 ${actual}`);
  }
  if (failures.length > 0) {
    for (const f of failures) console.error(`自检失败 ${f}`);
    return 1;
  }
  console.log(`自检通过：${cases.length} 个解析用例（徽章 / 下载链接 / windows 优先 / 不误取 IDE / 无版本）`);
  return 0;
}

async function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.selftest) return runSelftest();

  let baseline;
  try {
    baseline = readBaseline();
  } catch (error) {
    console.error(`基线读取失败：${error.message}`);
    return 2;
  }

  let latest = null;
  let fetchError = null;
  try {
    const html = opts.html
      ? fs.readFileSync(path.resolve(opts.html), 'utf8')
      : await fetchHtml(opts.url);
    latest = extractLatest(html);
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
    source: opts.html ? path.relative(ROOT, path.resolve(opts.html)) : opts.url,
    error: fetchError,
  };

  if (opts.json) {
    console.log(JSON.stringify(result, null, 2));
  } else if (fetchError) {
    console.log(`官方版本查询失败：${fetchError}（来源 ${result.source}）`);
  } else if (same) {
    console.log(`官方最新版 v${latest} 与适配基线 ${baseline.baselineId} 一致（v${baseline.appVersion}），无需跟随。`);
  } else {
    console.log(`发现官方新版本 v${latest}（基线 v${baseline.appVersion}）：`);
    console.log('  1) 按 docs/testing.md §2.10 在隔离沙箱取官方 en.json / zh-CN.json');
    console.log('  2) agcn check-official --official-en ... --official-zh ... 核对漂移');
    console.log('  3) 新增 manifests/baseline-<ver>.json 与锚点适配后重新跑门禁');
  }
  return fetchError ? 2 : same ? 0 : 1;
}

if (import.meta.filename === path.resolve(process.argv[1] ?? '')) {
  process.exit(await main());
}
