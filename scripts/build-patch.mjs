#!/usr/bin/env node
// scripts/build-patch.mjs v1.0.1
// 补丁构建门禁与源码分发打包：合成夹具验证 minimal/full 构建与生命周期，输出构建报告与源码 zip。

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { verifyPatchBuild } from "./build-patch-verify.mjs";
import { collectSourceEntries, createZip } from "./zip.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const DIST = path.join(ROOT, "dist");
const SOURCE_FILES = ["README.md", "LICENSE", "CHANGELOG.md", "VERSION", "package.json", "PROMPT.md"];
const SOURCE_DIRS = ["patch", "locales", "manifests", "scripts", "tests", "docs", ".github"];

function walk(dir, relPrefix, out) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === ".tmp" || entry.name === "node_modules") continue;
    const rel = relPrefix ? `${relPrefix}/${entry.name}` : entry.name;
    const abs = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(abs, rel, out);
    else if (entry.isFile()) out.push(rel);
  }
}

export function collectSourcePaths(root = ROOT) {
  const files = [...SOURCE_FILES];
  for (const dir of SOURCE_DIRS) walk(path.join(root, dir), dir, files);
  return files.sort();
}

async function run() {
  const version = fs.readFileSync(path.join(ROOT, "VERSION"), "utf8").trim();
  const pkg = JSON.parse(fs.readFileSync(path.join(ROOT, "package.json"), "utf8"));
  if (pkg.version !== version) throw new Error(`package.json 版本 ${pkg.version} 与 VERSION ${version} 不一致`);
  const baseline = JSON.parse(fs.readFileSync(path.join(ROOT, "manifests", "baseline-2.43.1.json"), "utf8"));

  const sandboxDir = fs.mkdtempSync(path.join(ROOT, ".tmp", "build-patch-"));
  let report;
  try {
    const verified = await verifyPatchBuild({ root: ROOT, baseline, toolVersion: version, sandboxDir });
    report = { ...verified, generatedAt: new Date().toISOString() };
  } finally {
    fs.rmSync(sandboxDir, { recursive: true, force: true });
  }

  fs.mkdirSync(DIST, { recursive: true });
  const reportPath = path.join(DIST, "build-report.json");
  fs.writeFileSync(reportPath, `${JSON.stringify(report, null, 2)}\n`);

  const sourcePaths = collectSourcePaths(ROOT);
  const zipName = `antigravity-cn-v${version}-source.zip`;
  const zipPath = path.join(DIST, zipName);
  const zipBuf = createZip(collectSourceEntries(ROOT, sourcePaths));
  fs.writeFileSync(zipPath, zipBuf);

  console.log(`补丁构建验证通过：v${version}（基线 ${report.baselineId}）`);
  for (const mode of ["minimal", "full"]) {
    const item = report.modes[mode];
    console.log(`  ${mode}: ${item.originalBytes} B → ${item.patchedBytes} B｜检查 ${item.jsFilesChecked} 个 JS｜patchedSha256=${item.patchedSha256}`);
  }
  console.log(`  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过`);
  console.log(`产物：dist/${zipName}（${sourcePaths.length} 文件，${zipBuf.length} B）`);
  console.log(`报告：dist/build-report.json`);
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  run().catch((err) => {
    console.error(`补丁构建失败：${err.message}`);
    process.exitCode = 1;
  });
}
