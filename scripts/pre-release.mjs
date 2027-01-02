#!/usr/bin/env node
// 发布前本地核对（只读，不创建 tag、不推送、不发布）
// 用法：node scripts/pre-release.mjs [--json] [--ci]
//   --ci  跳过「发布二进制存在」一项（CI 只跑 build-patch，不产出 release exe）
// 退出码：0 全部通过 / 1 有失败项 / 2 环境缺失（无法核对）
import fs from 'node:fs';
import path from 'node:path';
import { checkSourceZipDrift } from './source-zip-drift.mjs';

const ROOT = path.resolve(import.meta.dirname, '..');

function read(rel) {
  const p = path.join(ROOT, rel);
  return fs.existsSync(p) ? fs.readFileSync(p, 'utf8') : null;
}

function fileSize(rel) {
  const p = path.join(ROOT, rel);
  return fs.existsSync(p) ? fs.statSync(p).size : null;
}

function checkVersionConsistency(version) {
  const cargo = read('Cargo.toml') ?? '';
  const lock = read('Cargo.lock') ?? '';
  return [
    ['VERSION 与 Cargo.toml 一致', new RegExp(`^version\\s*=\\s*"${version.replace(/\./g, '\\.')}"`, 'm').test(cargo)],
    ['Cargo.lock 已记入该版本', lock.includes(`version = "${version}"`)],
  ];
}

function checkChangelog(version) {
  const text = read('CHANGELOG.md') ?? '';
  return [
    [`CHANGELOG 有 [${version}] 小节`, new RegExp(`^## \\[${version.replace(/\./g, '\\.')}\\]`, 'm').test(text)],
    ['CHANGELOG 保留 [Unreleased] 段', /^## \[Unreleased\]/m.test(text)],
  ];
}

function checkReadme(version) {
  const text = read('README.md') ?? '';
  return [
    [`README 徽章含 ${version}`, text.includes(`badge/version-${version}-`) || text.includes(`v${version}`)],
    [`README 当前状态标题含 ${version}`, text.includes(`## 当前状态（\`${version}\``) || text.includes(version)],
  ];
}

function checkDist(version, skipExe) {
  const exe = `dist/agcn-v${version}-windows-x64.exe`;
  const zip = `dist/antigravity-cn-v${version}-source.zip`;
  const report = 'dist/build-report.json';
  const exeSize = fileSize(exe);
  const zipSize = fileSize(zip);
  const reportText = read(report);
  let reportVersion = null;
  let fixtureOnly = null;
  if (reportText) {
    try {
      const data = JSON.parse(reportText);
      reportVersion = data.toolVersion ?? null;
      fixtureOnly = data.fixtureOnly ?? null;
    } catch {
      reportVersion = null;
    }
  }
  return [
    [`发布二进制存在（${exe}）`, skipExe ? null : Boolean(exeSize)],
    [`源码包存在（${zip}）`, Boolean(zipSize)],
    ['build-report.json 存在', Boolean(reportText)],
    ['build-report 的 toolVersion 与 VERSION 一致', reportVersion === version],
    ['build-report 标记为合成夹具构建', fixtureOnly === true],
  ];
}

function checkDocs(version) {
  const docs = read('docs/install-deploy.md') ?? '';
  const usage = read('docs/usage.md') ?? '';
  return [
    [`docs/install-deploy.md 含 "toolVersion": "${version}"`, docs.includes(`"toolVersion": "${version}"`)],
    [`docs/usage.md 标注当前 ${version}`, usage.includes(version)],
    ['docs/STATE.md 存在', Boolean(read('docs/STATE.md'))],
    ['docs/TASKS.md 存在', Boolean(read('docs/TASKS.md'))],
  ];
}

function main() {
  const argv = process.argv.slice(2);
  const json = argv.includes('--json');
  const skipExe = argv.includes('--ci');
  const version = (read('VERSION') ?? '').trim();
  if (!/^\d+\.\d+\.\d+$/.test(version)) {
    console.error('VERSION 缺失或格式非法，无法核对');
    return 2;
  }
  const groups = [
    ['版本一致性', checkVersionConsistency(version)],
    ['变更记录', checkChangelog(version)],
    ['README', checkReadme(version)],
    ['发布产物', checkDist(version, skipExe)],
    ['源码包', checkSourceZipDrift(ROOT, version)],
    ['文档', checkDocs(version)],
  ];
  const flat = groups.flatMap(([group, items]) => items.map(([name, ok]) => ({ group, name, ok })));
  const failures = flat.filter((item) => item.ok === false);
  const skipped = flat.filter((item) => item.ok === null);

  if (json) {
    console.log(
      JSON.stringify(
        { version, checked: flat.length, failures, skipped: skipped.length, ok: failures.length === 0 },
        null,
        2,
      ),
    );
  } else {
    for (const [group, items] of groups) {
      console.log(`[${group}]`);
      for (const [name, ok] of items) console.log(`  ${ok === null ? 'SKIP' : ok ? 'OK  ' : 'FAIL'} ${name}`);
    }
    if (failures.length === 0) {
      const note = skipped.length > 0 ? `，${skipped.length} 项跳过（${skipExe ? '未构建发布二进制' : '不适用'}）` : '';
      console.log(`\n核对通过：${flat.length - skipped.length} 项${note}（v${version}）。发布动作仍需人工确认：`);
      console.log(`  git tag -a v${version} -m "v${version}" && git push origin v${version}`);
      console.log('  （tag push 会触发 release.yml 自动构建并公开发布 GitHub Release，不可撤回）');
    } else {
      console.log(`\n核对失败：${failures.length} / ${flat.length} 项未通过`);
    }
  }
  return failures.length === 0 ? 0 : 1;
}

process.exit(main());
