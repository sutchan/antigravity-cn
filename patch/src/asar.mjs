// patch/src/asar.mjs v1.1.1
// 纯 Node 的 Electron asar 读写：解析头部、按需读取条目、替换/追加文件后重打包。
// 仅重写 packed 条目偏移；unpacked 条目保持外部文件不变。

import { verifyFailed } from "./errors.mjs";

function normalizeRel(rel) {
  if (typeof rel !== "string" || !rel.trim()) {
    throw new Error("asar 路径不能为空");
  }
  const norm = rel.replace(/\\/g, "/").replace(/^\/+/, "");
  const parts = norm.split("/");
  if (parts.some((p) => p === "" || p === "." || p === "..")) {
    throw new Error(`非法 asar 路径：${rel}`);
  }
  return norm;
}

export function parseAsar(buffer) {
  if (!Buffer.isBuffer(buffer) || buffer.length < 16) {
    throw verifyFailed("app.asar 文件过短或已损坏");
  }
  if (buffer.readUInt32LE(0) !== 4) throw verifyFailed("app.asar 头部格式无效（缺少尺寸前缀）");
  const headerPickleSize = buffer.readUInt32LE(4);
  if (headerPickleSize < 8 || 8 + headerPickleSize > buffer.length) throw verifyFailed("app.asar 头部长度越界");
  const payloadSize = buffer.readUInt32LE(8);
  const strLen = buffer.readUInt32LE(12);
  if (headerPickleSize !== 4 + payloadSize || strLen > payloadSize - 4) {
    throw verifyFailed("app.asar 头部 pickle 结构无效");
  }
  let header;
  try {
    header = JSON.parse(buffer.subarray(16, 16 + strLen).toString("utf8"));
  } catch {
    throw verifyFailed("app.asar 头部 JSON 无法解析");
  }
  if (!header || typeof header !== "object" || !header.files || typeof header.files !== "object") {
    throw verifyFailed("app.asar 头部缺少 files 映射");
  }
  return { header, filesOffset: 8 + headerPickleSize };
}

function getEntry(header, relPath) {
  const parts = normalizeRel(relPath).split("/");
  let node = header;
  for (const part of parts) {
    if (!node.files || !Object.prototype.hasOwnProperty.call(node.files, part)) {
      return undefined;
    }
    node = node.files[part];
  }
  return node;
}

export function listFiles(header) {
  const out = [];
  const walk = (node, prefix) => {
    for (const [name, child] of Object.entries(node.files || {})) {
      const rel = prefix ? `${prefix}/${name}` : name;
      if (child && typeof child === "object" && child.files) {
        walk(child, rel);
      } else if (child && typeof child === "object") {
        out.push({ path: rel, entry: child });
      }
    }
  };
  walk(header, "");
  return out;
}

// 条目偏移/尺寸统一校验：readEntry 与重打包读取原条目共用，避免越界静默截断
function entryRange(parsed, entry, relPath, bufferLength) {
  const offset = Number(entry.offset);
  const size = Number(entry.size);
  const start = parsed.filesOffset + offset;
  const end = start + size;
  const valid = Number.isSafeInteger(offset) && Number.isSafeInteger(size) && offset >= 0 && size >= 0 && Number.isSafeInteger(start) && Number.isSafeInteger(end) && start >= parsed.filesOffset && end <= bufferLength;
  if (!valid) {
    throw verifyFailed(`app.asar 条目偏移越界：${relPath}`);
  }
  return { start, end };
}

export function readAsarPackageVersion(buffer, parsed) {
  try {
    const pkg = JSON.parse(readEntry(buffer, parsed, "package.json").toString("utf8"));
    return typeof pkg.version === "string" && pkg.version ? pkg.version : null;
  } catch { return null; }
}

export function readEntry(buffer, parsed, relPath) {
  const entry = getEntry(parsed.header, relPath);
  if (!entry || entry.files) {
    throw verifyFailed(`app.asar 中缺少文件：${relPath}`);
  }
  if (entry.unpacked) {
    throw verifyFailed(`不支持直接读取 unpacked 文件：${relPath}`);
  }
  const { start, end } = entryRange(parsed, entry, relPath, buffer.length);
  return buffer.subarray(start, end);
}

function pickleHeader(header) {
  const json = Buffer.from(JSON.stringify(header), "utf8");
  const alignedLen = Math.ceil(json.length / 4) * 4;
  const payloadSize = 4 + alignedLen;
  const headerPickleSize = 4 + payloadSize;
  const out = Buffer.alloc(8 + headerPickleSize);
  out.writeUInt32LE(4, 0);
  out.writeUInt32LE(headerPickleSize, 4);
  out.writeUInt32LE(payloadSize, 8);
  out.writeUInt32LE(json.length, 12);
  json.copy(out, 16);
  return out;
}

export function patchAsarBuffer(originalBuffer, originalParsed, changes = {}) {
  const replace = changes.replace || {};
  const add = changes.add || {};
  const newHeader = JSON.parse(JSON.stringify(originalParsed.header));
  const originalFiles = listFiles(originalParsed.header);
  const byPath = new Map(originalFiles.map((item) => [item.path, item.entry]));
  const newData = new Map();

  for (const [rawRel, data] of Object.entries(replace)) {
    const rel = normalizeRel(rawRel);
    const entry = byPath.get(rel);
    if (!entry || entry.files) throw new Error(`待替换文件不存在：${rel}`);
    if (entry.unpacked) throw new Error(`不支持替换 unpacked 文件：${rel}`);
    if (!Buffer.isBuffer(data)) throw new Error(`替换内容必须为 Buffer：${rel}`);
    newData.set(rel, data);
  }

  const addedPaths = [];
  for (const [rawRel, data] of Object.entries(add)) {
    const rel = normalizeRel(rawRel);
    if (byPath.has(rel)) throw new Error(`新增文件已存在：${rel}`);
    if (!Buffer.isBuffer(data)) throw new Error(`新增内容必须为 Buffer：${rel}`);
    const parts = rel.split("/");
    let node = newHeader;
    for (let i = 0; i < parts.length - 1; i += 1) {
      const part = parts[i];
      if (!node.files) throw new Error(`新增路径的父级不是目录：${rel}`);
      if (!node.files[part]) node.files[part] = { files: {} };
      node = node.files[part];
      if (!node.files) throw new Error(`新增路径的父级不是目录：${rel}`);
    }
    node.files[parts[parts.length - 1]] = { size: data.length };
    addedPaths.push(rel);
    newData.set(rel, data);
  }
  addedPaths.sort();

  const order = originalFiles
    .filter((item) => !item.entry.unpacked)
    .sort((a, b) => Number(a.entry.offset) - Number(b.entry.offset))
    .map((item) => item.path)
    .concat(addedPaths);

  const parts = [];
  let offset = 0;
  for (const rel of order) {
    const outEntry = getEntry(newHeader, rel);
    let data;
    if (newData.has(rel)) {
      data = newData.get(rel);
    } else {
      const orig = byPath.get(rel);
      const { start, end } = entryRange(originalParsed, orig, rel, originalBuffer.length);
      data = originalBuffer.subarray(start, end);
    }
    outEntry.offset = typeof outEntry.offset === "number" ? offset : String(offset);
    outEntry.size = data.length;
    offset += data.length;
    parts.push(data);
  }

  const headerBuf = pickleHeader(newHeader);
  return Buffer.concat([headerBuf, ...parts], headerBuf.length + offset);
}

export function createAsarBuffer(files) {
  const header = { files: {} };
  for (const [rawRel, data] of Object.entries(files)) {
    const rel = normalizeRel(rawRel);
    const parts = rel.split("/");
    let node = header;
    for (let i = 0; i < parts.length - 1; i += 1) {
      const part = parts[i];
      if (!node.files[part]) node.files[part] = { files: {} };
      node = node.files[part];
    }
    node.files[parts[parts.length - 1]] = { size: data.length, offset: "0" };
  }
  const empty = { header: { files: {} }, filesOffset: 16 };
  return patchAsarBuffer(Buffer.alloc(0), empty, { add: files });
}
