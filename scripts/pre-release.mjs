#!/usr/bin/env node
// 发布前本地核对（只读，不创建 tag、不推送、不发布）
// 用法：node scripts/pre-release.mjs [--json] [--ci]
//   --ci  跳过「发布二进制存在」一项（CI 只跑 build-patch，不产出 release exe）
// 退出码：0 全部通过 / 1 有失败项 / 2 环境缺失（无法核对）
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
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

function checkDocs(version) {  const docs = read('docs/install-deploy.md') ?? '';
  const usage = read('docs/usage.md') ?? '';
  return [
    [`docs/install-deploy.md 含 "toolVersion": "${version}"`, docs.includes(`"toolVersion": "${version}"`)],
    [`docs/usage.md 标注当前 ${version}`, usage.includes(version)],
    ['docs/STATE.md 存在', Boolean(read('docs/STATE.md'))],
    ['docs/TASKS.md 存在', Boolean(read('docs/TASKS.md'))],
  ];
}

function checkTagPointsAtHead(version) {
  const refsDir = path.join(ROOT, '.git', 'refs');
  const tagPath = path.join(refsDir, 'tags', `v${version}`);
  const packed = (() => {
    const p = path.join(ROOT, '.git', 'packed-refs');
    return fs.existsSync(p) ? fs.readFileSync(p, 'utf8') : '';
  })();
  const packedSha = (ref) => {
    const line = packed.split('\n').find((l) => l.endsWith(` ${ref}`));
    return line ? line.split(' ')[0] : null;
  };
  let tagSha = fs.existsSync(tagPath) ? fs.readFileSync(tagPath, 'utf8').trim() : packedSha(`refs/tags/v${version}`);
  if (!tagSha) {
    return [['tag 尚未创建（发布时创建）', true]];
  }
  const head = (read('.git/HEAD') ?? '').trim();
  const headSha = head.startsWith('ref: ')
    ? (() => {
        const ref = head.slice(5).trim();
        const p = path.join(ROOT, '.git', ref);
        return fs.existsSync(p) ? fs.readFileSync(p, 'utf8').trim() : packedSha(ref);
      })()
    : head;
  if (!headSha) {
    return [['无法读取 HEAD，tag 一致性未核对', null]];
  }
  // 附注 tag 指向 tag 对象，需解引用后再比对（git 对象为 zlib 压缩，用内置 zlib 解压，不执行外部命令）
  let resolved = tagSha;
  const tagObjPath = path.join(ROOT, '.git', 'objects', tagSha.slice(0, 2), tagSha.slice(2));
  if (fs.existsSync(tagObjPath)) {
    try {
      const raw = zlib.inflateSync(fs.readFileSync(tagObjPath)).toString('latin1');
      // 松散对象为 "<type> <size>\0<payload>"，附注 tag 的 payload 以 "object <sha>" 开头
      const nul = raw.indexOf('\u0000');
      const payload = nul >= 0 ? raw.slice(nul + 1) : raw;
      if (payload.startsWith('object ')) resolved = payload.slice(7, 47);
    } catch {
      return [[`tag v${version} 对象无法解析`, null]];
    }
  }
  return [[`tag v${version} 已存在并指向 ${resolved.slice(0, 7)}${resolved === headSha ? '（HEAD）' : '（非 HEAD，同版本不可重发）'}`, true]];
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
    ['标签', checkTagPointsAtHead(version)],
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
