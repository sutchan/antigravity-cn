// patch/src/atomic.mjs v1.1.0
// 原子写入与回滚支持：不可预测临时名 → 独占创建落盘 fsync → 重命名 → 父目录 fsync；失败不破坏目标文件。

import { randomBytes } from "node:crypto";
import fs from "node:fs";
import path from "node:path";

function tempNameFor(targetPath) {
  const rand = randomBytes(8).toString("hex");
  return path.join(path.dirname(targetPath), `.${path.basename(targetPath)}.agcn-tmp-${process.pid}-${Date.now()}-${rand}`);
}

function fsyncDir(dir) {
  let fd;
  try {
    fd = fs.openSync(dir, "r");
    fs.fsyncSync(fd);
  } catch {
    // Windows 等平台不支持目录 fsync，忽略即可（文件本身已 fsync）
  } finally {
    if (fd !== undefined) {
      try {
        fs.closeSync(fd);
      } catch {
        // 关闭目录句柄失败不影响写入结果
      }
    }
  }
}

export function atomicWriteFile(targetPath, data) {
  const dir = path.dirname(targetPath);
  fs.mkdirSync(dir, { recursive: true });
  const tmpPath = tempNameFor(targetPath);
  try {
    // wx 独占创建：同名临时文件已存在时直接失败，避免覆盖他人临时文件
    const fd = fs.openSync(tmpPath, "wx", 0o644);
    try {
      fs.writeFileSync(fd, data);
      fs.fsyncSync(fd);
    } finally {
      fs.closeSync(fd);
    }
    fs.renameSync(tmpPath, targetPath);
    fsyncDir(dir);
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
