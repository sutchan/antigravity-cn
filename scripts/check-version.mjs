// scripts/check-version.mjs v1.0.1
// 版本单一来源一致性检查：VERSION 与 package.json 为基准，核对 README 徽章、CHANGELOG 版本小节与关键文档版本口径。

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const read = (rel) => fs.readFileSync(path.join(ROOT, rel), "utf8");
const failures = [];

function expect(condition, message) {
  if (!condition) failures.push(message);
}

const version = read("VERSION").trim();
expect(/^\d+\.\d+\.\d+$/.test(version), `VERSION 不是合法语义版本：${version}`);

const pkg = JSON.parse(read("package.json"));
expect(pkg.version === version, `package.json version（${pkg.version}）与 VERSION（${version}）不一致`);

const readme = read("README.md");
expect(readme.includes(`version-${version}-`), `README.md 版本徽章未同步 ${version}`);
expect(readme.includes(`## 当前状态（\`${version}\``), `README.md 当前状态标题未标注 ${version}`);

const changelog = read("CHANGELOG.md");
expect(changelog.includes(`## [${version}]`), `CHANGELOG.md 缺少 [${version}] 小节`);

const installDeploy = read("docs/install-deploy.md");
expect(installDeploy.includes(`"toolVersion": "${version}"`), `docs/install-deploy.md 清单示例 toolVersion 未同步 ${version}`);
expect(installDeploy.includes(`查看工具版本（${version}）`), `docs/install-deploy.md CLI 版本示例未同步 ${version}`);

const usage = read("docs/usage.md");
expect(usage.includes(`（当前 \`${version}\`）`), `docs/usage.md --version 示例未同步 ${version}`);

const architecture = read("docs/architecture.md");
expect(architecture.includes(`"toolVersion": "${version}"`), `docs/architecture.md 清单示例 toolVersion 未同步 ${version}`);

const ci = read(".github/workflows/ci.yml");
expect(ci.includes("npm run build:patch"), "CI 缺少补丁构建门禁 build:patch");
expect(ci.includes("actions/upload-artifact@v4"), "CI 缺少构建产物上传步骤");

const release = read(".github/workflows/release.yml");
expect(release.includes("softprops/action-gh-release@v2"), "标签发布工作流缺少 Release 资产上传步骤");

if (failures.length > 0) {
  for (const message of failures) console.error(`版本一致性失败：${message}`);
  process.exitCode = 1;
} else {
  console.log(`版本一致性检查通过：v${version}`);
}
