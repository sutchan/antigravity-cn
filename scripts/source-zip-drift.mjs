// 源码包漂移检测（只读）：dist 源码 zip 的条目集合与未压缩大小，必须与打包规则在磁盘上的现状一致。
// 规则镜像 src/build_patch_source.rs：白名单文件 + 十个源码目录遍历（跳过 .tmp / node_modules / target）。
import fs from 'node:fs';
import path from 'node:path';

const SOURCE_FILES = [
  'Cargo.toml',
  'Cargo.lock',
  'README.md',
  'LICENSE',
  'CHANGELOG.md',
  'VERSION',
  'PROMPT.md',
  'vercel.json',
];
const SOURCE_DIRS = ['src', 'runtime', 'locales', 'manifests', 'tests', 'docs', '.github', '.githooks', 'scripts', 'landing'];
const SKIP = new Set(['.tmp', 'node_modules', 'target']);

function walk(root, dir, prefix, out) {
  let entries;
  try {
    entries = fs.readdirSync(path.join(root, dir), { withFileTypes: true });
  } catch {
    return;
  }
  for (const entry of entries) {
    if (SKIP.has(entry.name)) continue;
    const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) walk(root, path.join(dir, entry.name), rel, out);
    else if (entry.isFile()) out.push(rel);
  }
}

export function collectSourcePaths(root) {
  const out = [...SOURCE_FILES];
  for (const dir of SOURCE_DIRS) walk(root, dir, dir, out);
  return out.filter((rel) => fs.statSync(path.join(root, rel), { throwIfNoEntry: false })?.isFile()).sort();
}

/** 解析 zip 中央目录，返回 [{ name, size }]；无法解析时抛错。 */
export function readZipEntries(file) {
  const buf = fs.readFileSync(file);
  let eocd = -1;
  for (let i = buf.length - 22; i >= 0 && i >= buf.length - 22 - 65535; i--) {
    if (buf.readUInt32LE(i) === 0x06054b50) {
      eocd = i;
      break;
    }
  }
  if (eocd < 0) throw new Error('找不到 zip 中央目录结尾');
  const total = buf.readUInt16LE(eocd + 10);
  let off = buf.readUInt32LE(eocd + 16);
  const out = [];
  for (let i = 0; i < total; i++) {
    if (buf.readUInt32LE(off) !== 0x02014b50) throw new Error('中央目录条目损坏');
    const size = buf.readUInt32LE(off + 24);
    const nameLen = buf.readUInt16LE(off + 28);
    const extraLen = buf.readUInt16LE(off + 30);
    const commentLen = buf.readUInt16LE(off + 32);
    const name = buf.subarray(off + 46, off + 46 + nameLen).toString('utf8');
    out.push({ name, size });
    off += 46 + nameLen + extraLen + commentLen;
  }
  return out;
}

/** 返回 [名称, 布尔] 列表；zip 缺失时两项均为 null（跳过）。 */
export function checkSourceZipDrift(root, version) {
  const zipRel = `dist/antigravity-cn-v${version}-source.zip`;
  const zipPath = path.join(root, zipRel);
  if (!fs.existsSync(zipPath)) {
    return [
      ['源码包条目与打包规则一致', null],
      ['源码包条目大小与磁盘一致', null],
    ];
  }
  let entries;
  try {
    entries = readZipEntries(zipPath);
  } catch {
    return [
      ['源码包可解析（zip 中央目录）', false],
      ['源码包条目大小与磁盘一致', false],
    ];
  }
  const expected = collectSourcePaths(root);
  const packed = entries.map((e) => e.name).sort();
  const sameSet = expected.length === packed.length && expected.every((rel, i) => rel === packed[i]);
  const stale = entries.filter((e) => {
    const disk = fs.statSync(path.join(root, e.name), { throwIfNoEntry: false });
    return disk?.isFile() && disk.size !== e.size;
  });
  return [
    [`源码包条目与打包规则一致（${packed.length} 项）`, sameSet],
    ['源码包条目大小与磁盘一致', stale.length === 0],
  ];
}
