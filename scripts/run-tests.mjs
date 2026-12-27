// scripts/run-tests.mjs v1.0.0
// 收集 tests/*.test.mjs 并以显式文件列表调用 node --test，兼容 Node 20（不展开引号 glob）与 Node 24（不接受目录参数）。

import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const testsDir = path.join(ROOT, "tests");
const files = fs
  .readdirSync(testsDir)
  .filter((name) => name.endsWith(".test.mjs"))
  .sort()
  .map((name) => path.join(testsDir, name));

if (files.length === 0) {
  console.error("未找到 tests/*.test.mjs 测试文件");
  process.exit(1);
}

const result = spawnSync(process.execPath, ["--test", ...files], { stdio: "inherit" });
if (result.error) {
  console.error(`运行测试失败：${result.error.message}`);
  process.exit(1);
}
process.exit(result.status ?? 1);
