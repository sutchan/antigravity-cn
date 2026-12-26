// patch/src/hash.mjs v1.0.0
// SHA-256 计算：安装前识别原始文件、备份校验与还原后比对均以此为准。

import crypto from "node:crypto";
import fs from "node:fs";

export function sha256Buffer(buffer) {
  return crypto.createHash("sha256").update(buffer).digest("hex");
}

export function sha256File(filePath) {
  const hash = crypto.createHash("sha256");
  const fd = fs.openSync(filePath, "r");
  try {
    const chunk = Buffer.allocUnsafe(1024 * 1024);
    let read = 0;
    while ((read = fs.readSync(fd, chunk, 0, chunk.length, null)) > 0) {
      hash.update(chunk.subarray(0, read));
    }
  } finally {
    fs.closeSync(fd);
  }
  return hash.digest("hex");
}

export function shortHash(hash) {
  return typeof hash === "string" ? hash.slice(0, 12) : "";
}
