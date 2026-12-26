// patch/src/errors.mjs v1.0.0
// 统一退出码与可预期错误类型；命令层据此输出脱敏信息并决定进程退出状态。

export const EXIT_CODES = Object.freeze({
  OK: 0,
  USAGE: 1,
  INTERNAL: 2,
  INCOMPATIBLE: 10,
  APP_RUNNING: 11,
  VERIFY_FAILED: 12,
  IO_FAILED: 13,
  NOT_INSTALLED: 14,
});

export class PatchError extends Error {
  constructor(exitCode, message, details) {
    super(message);
    this.name = "PatchError";
    this.exitCode = exitCode;
    this.details = details;
  }
}

export function usageError(message, details) {
  return new PatchError(EXIT_CODES.USAGE, message, details);
}

export function incompatible(message, details) {
  return new PatchError(EXIT_CODES.INCOMPATIBLE, message, details);
}

export function verifyFailed(message, details) {
  return new PatchError(EXIT_CODES.VERIFY_FAILED, message, details);
}

export function ioFailed(message, details) {
  return new PatchError(EXIT_CODES.IO_FAILED, message, details);
}

export function notInstalled(message, details) {
  return new PatchError(EXIT_CODES.NOT_INSTALLED, message, details);
}
