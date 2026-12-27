#!/usr/bin/env node
// scripts/review-lexicon.mjs v1.0.0
// 词库人工终审辅助工具（T-M2-01）：按状态/模块筛选并生成可复现抽样的 en/zh 对照表与审校进度清单。
// 用法：node scripts/review-lexicon.mjs [--kind main|renderer|glossary|all] [--module <name>]
//       [--status <status>] [--sample <n>] [--seed <n>] [--format markdown|json] [--out <path>]

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

function readJson(root, rel) {
  return JSON.parse(fs.readFileSync(path.join(root, rel), "utf8"));
}

function mulberry32(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// 按 key 排序后用固定种子洗牌，保证同参数结果可复现
export function sampleEntries(entries, count, seed = 20261226) {
  const sorted = [...entries].sort((a, b) => String(a.key ?? a.en).localeCompare(String(b.key ?? b.en)));
  if (!count || count >= sorted.length) return sorted;
  const rand = mulberry32(seed);
  for (let i = sorted.length - 1; i > 0; i -= 1) {
    const j = Math.floor(rand() * (i + 1));
    [sorted[i], sorted[j]] = [sorted[j], sorted[i]];
  }
  return sorted.slice(0, count);
}

function countBy(items, key) {
  const out = {};
  for (const item of items) out[item[key]] = (out[item[key]] || 0) + 1;
  return out;
}

export function buildReviewData(root = ROOT) {
  const main = readJson(root, "locales/zh-CN/main.json");
  const renderer = readJson(root, "locales/zh-CN/renderer-extra.json");
  const glossary = readJson(root, "locales/zh-CN/glossary.json");
  return {
    main: { entries: main.entries, status: countBy(main.entries, "status"), modules: countBy(main.entries, "module") },
    renderer: { entries: renderer.entries, status: countBy(renderer.entries, "status") },
    glossary: {
      terms: glossary.terms,
      status: countBy(glossary.terms, "status"),
      conventions: glossary.conventions ?? [],
    },
  };
}

function filterEntries(data, { kind = "all", module: moduleName, status }) {
  const out = {};
  if (kind === "all" || kind === "main") {
    let entries = data.main.entries;
    if (moduleName) entries = entries.filter((e) => e.module === moduleName);
    if (status) entries = entries.filter((e) => e.status === status);
    out.main = entries;
  }
  if (kind === "all" || kind === "renderer") {
    let entries = data.renderer.entries;
    if (status) entries = entries.filter((e) => e.status === status);
    out.renderer = entries;
  }
  if (kind === "all" || kind === "glossary") {
    let terms = data.glossary.terms;
    if (status) terms = terms.filter((t) => t.status === status);
    out.glossary = terms;
  }
  return out;
}

const cell = (value) => String(value ?? "").replace(/\|/g, "\\|").replace(/\r?\n/g, " ");

function statusLine(label, counts) {
  const parts = Object.entries(counts).map(([k, v]) => `${k} ${v}`);
  return `- ${label}：${parts.join(" / ") || "0"}`;
}

export function renderReviewMarkdown(data, options = {}) {
  const { kind = "all", module: moduleName, status, sample = 15, seed = 20261226 } = options;
  const filtered = filterEntries(data, { kind, module: moduleName, status });
  const scopeNote = [
    `范围：kind=${kind}`,
    moduleName ? `module=${moduleName}` : null,
    status ? `status=${status}` : null,
    `sample=${sample}（0 表示全部）`,
    `seed=${seed}`,
  ].filter(Boolean).join("，");
  const lines = [
    "# 词库人工终审对照表（T-M2-01）",
    "",
    `> ${scopeNote}。审校流程见 \`docs/glossary.md\` 与 \`docs/requirements.md\` §10 第 4 条；`,
    "> 逐条确认后把对应条目 `status` 从 `ai-reviewed` 改为 `reviewed`，再运行 `npm run validate` 复核。",
    "",
    "## 审校进度清单",
    "",
    statusLine("main.json", data.main.status),
    ...Object.entries(data.main.modules).sort(([a], [b]) => a.localeCompare(b)).map(([m, n]) => `  - 模块 ${m}：${n} 条`),
    statusLine("renderer-extra.json", data.renderer.status),
    statusLine("glossary.json", data.glossary.status),
    "",
  ];
  if (filtered.main) {
    const rows = sampleEntries(filtered.main, sample, seed);
    lines.push(`## 主进程词库（main.json）抽样 ${rows.length} / ${filtered.main.length} 条`, "");
    lines.push("| 审校 | key | module | 英文 | 中文 | 说明 | 状态 |", "| --- | --- | --- | --- | --- | --- | --- |");
    for (const e of rows) {
      lines.push(`| [ ] | \`${cell(e.key)}\` | ${cell(e.module)} | ${cell(e.en)} | ${cell(e.zh)} | ${cell(e.note)} | ${cell(e.status)} |`);
    }
    lines.push("");
  }
  if (filtered.renderer) {
    const rows = sampleEntries(filtered.renderer, sample, seed);
    lines.push(`## 渲染层词库（renderer-extra.json）抽样 ${rows.length} / ${filtered.renderer.length} 条`, "");
    lines.push("| 审校 | key / 英文 | 中文 | 位置 | 状态 |", "| --- | --- | --- | --- | --- |");
    for (const e of rows) {
      lines.push(`| [ ] | ${cell(e.en)} | ${cell(e.zh)} | ${cell(e.location)} | ${cell(e.status)} |`);
    }
    lines.push("");
  }
  if (filtered.glossary) {
    const rows = sampleEntries(filtered.glossary, sample, seed);
    lines.push(`## 术语表（glossary.json）抽样 ${rows.length} / ${filtered.glossary.length} 条`, "");
    lines.push("| 审校 | 英文 | 中文 | 保留英文 | 说明 | 状态 |", "| --- | --- | --- | --- | --- | --- |");
    for (const t of rows) {
      lines.push(`| [ ] | ${cell(t.en)} | ${cell(t.zh)} | ${t.keepEnglish ? "是" : "否"} | ${cell(t.note)} | ${cell(t.status)} |`);
    }
    lines.push("");
  }
  return `${lines.join("\n")}\n`;
}

function parseArgs(argv) {
  const options = { kind: "all", sample: 15, seed: 20261226, format: "markdown", out: null, module: null, status: null };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--help" || arg === "-h") options.help = true;
    else if (arg === "--all") options.sample = 0;
    else if (["--kind", "--module", "--status", "--sample", "--seed", "--format", "--out"].includes(arg)) {
      const value = argv[++i];
      if (value === undefined || value.startsWith("--")) throw new Error(`选项 ${arg} 缺少参数值`);
      const key = arg.slice(2);
      if (key === "sample" || key === "seed") options[key] = Number(value);
      else options[key] = value;
    } else {
      throw new Error(`未知参数：${arg}`);
    }
  }
  if (!["main", "renderer", "glossary", "all"].includes(options.kind)) throw new Error("--kind 仅支持 main/renderer/glossary/all");
  if (!["markdown", "json"].includes(options.format)) throw new Error("--format 仅支持 markdown/json");
  if (!Number.isInteger(options.sample) || options.sample < 0) throw new Error("--sample 必须为 >= 0 的整数");
  if (!Number.isInteger(options.seed)) throw new Error("--seed 必须为整数");
  return options;
}

function main(argv = process.argv.slice(2)) {
  const options = parseArgs(argv);
  if (options.help) {
    console.log("用法：node scripts/review-lexicon.mjs [--kind main|renderer|glossary|all] [--module <name>] [--status <status>] [--sample <n>] [--seed <n>] [--format markdown|json] [--out <path>]");
    return;
  }
  const data = buildReviewData(ROOT);
  const output = options.format === "json"
    ? `${JSON.stringify({ options, data }, null, 2)}\n`
    : renderReviewMarkdown(data, options);
  if (options.out) {
    const target = path.resolve(process.cwd(), options.out);
    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.writeFileSync(target, output, "utf8");
    console.log(`已生成审校对照表：${target}`);
  } else {
    process.stdout.write(output);
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    main();
  } catch (err) {
    console.error(`错误：${err.message}`);
    process.exitCode = 1;
  }
}
