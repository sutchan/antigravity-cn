// patch/src/atomic.mjs v1.0.0
// 原子写入与回滚支持：临时文件 → 落盘 fsync → 重命名；失败不破坏目标文件。

import fs from "node:fs";
import path from "node:path";

function tempNameFor(targetPath) {
  const rand = Math.random().toString(16).slice(2, 10);
  return path.join(path.dirname(targetPath), `.${path.basename(targetPath)}.agcn-tmp-${process.pid}-${Date.now()}-${rand}`);
}

export function atomicWriteFile(targetPath, data) {
  const dir = path.dirname(targetPath);
  fs.mkdirSync(dir, { recursive: true });
  const tmpPath = tempNameFor(targetPath);
  try {
    const fd = fs.openSync(tmpPath, "w", 0o644);
    try {
      fs.writeFileSync(fd, data);
      fs.fsyncSync(fd);
    } finally {
      fs.closeSync(fd);
    }
    fs.renameSync(tmpPath, targetPath);
  } catch (err) {
    try {
      fs.rmSync(tmpPath, { force: true });
    } catch {
      // 清理临时文件失败不覆盖原始错误
    }
    throw err;
  }
}

export function removeFileIfExists(filePath) {
  try {
    fs.rmSync(filePath, { force: true });
  } catch {
    // 忽略不存在或已清理的情况
  }
}

export function readFileIfExists(filePath) {
  try {
    return fs.readFileSync(filePath);
  } catch (err) {
    if (err && err.code === "ENOENT") return null;
    throw err;
  }
}
