#!/usr/bin/env node
// scripts/audit-boundaries.mjs v1.0.0
// M4 剩余边界静态审计（T-M4-01 可自动化部分）：核对系统 UI 类别词库覆盖与主进程注入符号存在性。
// 仅静态检查，不代表真实桌面交互验收；剩余人工边界仍以 docs/testing.md 为准。
// 用法：node scripts/audit-boundaries.mjs [--json] [--out <path>]

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

export const CATEGORIES = [
  { id: "system-dialogs", label: "系统对话框（退出/更新/错误/文件选择）", taskRefs: "T-SHELL-01/02/03/07", dict: "main", modules: ["main", "ipc", "updater"] },
  { id: "tray-notification", label: "托盘与系统通知", taskRefs: "T-SHELL-04", dict: "main", modules: ["tray", "computer"] },
  { id: "ssh-prompts", label: "SSH 提示与错误", taskRefs: "T-SHELL-06", dict: "main", modules: ["ssh-prompts"] },
  { id: "remote-disconnected", label: "远程连接与断连页", taskRefs: "T-SHELL-06", dict: "main", modules: ["remote", "remote-error", "disconnected"] },
  { id: "device-auth-security", label: "设备授权/WebAuthn/证书安全弹窗", taskRefs: "T-SHELL-06", dict: "main", modules: ["deviceChooser", "webauthn", "popup-security"] },
  { id: "wsl", label: "WSL 菜单与警告", taskRefs: "T-MENU-03", dict: "main", modules: ["wsl"] },
  { id: "auxiliary-pages", label: "向导/启动页/自绘窗口按钮/WebView 权限", taskRefs: "T-SHELL-05", dict: "main", modules: ["wizard", "splash", "windowControls", "webview"] },
  { id: "settings-language-static", label: "设置/语言/更新类渲染层文案（静态词条）", taskRefs: "T-I18N-02/03/04", dict: "renderer", enPattern: "language|restart|update|setting|sign in|feedback" },
];

export const HOOK_NEEDLES = [
  { id: "dialog-showErrorBox", file: "patch/runtime/main-shell.js", needle: "showErrorBox" },
  { id: "dialog-showMessageBox", file: "patch/runtime/main-shell.js", needle: '"showMessageBox"' },
  { id: "dialog-showMessageBoxSync", file: "patch/runtime/main-shell.js", needle: '"showMessageBoxSync"' },
  { id: "dialog-showOpenDialog", file: "patch/runtime/main-shell.js", needle: '"showOpenDialog"' },
  { id: "dialog-showSaveDialog", file: "patch/runtime/main-shell.js", needle: '"showSaveDialog"' },
  { id: "web-contents-created", file: "patch/runtime/main-shell.js", needle: "web-contents-created" },
  { id: "data-url-translate", file: "patch/runtime/main-shell.js", needle: "translateDataUrl" },
  { id: "executeJavaScript-status", file: "patch/runtime/main-shell.js", needle: "translateStatusCode" },
  { id: "menu-buildFromTemplate", file: "patch/runtime/main-menu.js", needle: "Menu.buildFromTemplate" },
  { id: "menu-setApplicationMenu", file: "patch/runtime/main-menu.js", needle: "Menu.setApplicationMenu" },
  { id: "tray-setToolTip", file: "patch/runtime/main-menu.js", needle: "proto.setToolTip" },
  { id: "tray-setContextMenu", file: "patch/runtime/main-menu.js", needle: "proto.setContextMenu" },
  { id: "menu-apply-after-setup", file: "patch/runtime/main-menu.js", needle: "applyApplicationMenu" },
];

function readJson(root, rel) {
  return JSON.parse(fs.readFileSync(path.join(root, rel), "utf8"));
}

function auditCategory(category, dicts) {
  const source = category.dict === "main" ? dicts.main : dicts.renderer;
  const pattern = category.enPattern ? new RegExp(category.enPattern, "i") : null;
  const entries = source.filter((entry) => {
    if (category.modules) return category.modules.includes(entry.module);
    return pattern.test(entry.en);
  });
  const unreviewed = entries.filter((entry) => entry.status === "ai-reviewed").length;
  const translated = entries.filter((entry) => typeof entry.zh === "string" && entry.zh.trim().length > 0).length;
  return {
    id: category.id,
    label: category.label,
    taskRefs: category.taskRefs,
    dictionary: category.dict === "main" ? "locales/zh-CN/main.json" : "locales/zh-CN/renderer-extra.json",
    total: entries.length,
    translated,
    unreviewed,
    status: entries.length > 0 && translated === entries.length ? "static-covered" : "missing",
    examples: entries.slice(0, 3).map((entry) => `${entry.en} → ${entry.zh}`),
  };
}

export function auditBoundaries({ root = ROOT } = {}) {
  const dicts = {
    main: readJson(root, "locales/zh-CN/main.json").entries,
    renderer: readJson(root, "locales/zh-CN/renderer-extra.json").entries,
  };
  const categories = CATEGORIES.map((category) => auditCategory(category, dicts));
  const fileCache = new Map();
  const hooks = HOOK_NEEDLES.map((item) => {
    if (!fileCache.has(item.file)) {
      const full = path.join(root, item.file);
      fileCache.set(item.file, fs.existsSync(full) ? fs.readFileSync(full, "utf8") : "");
    }
    return { id: item.id, file: item.file, needle: item.needle, ok: fileCache.get(item.file).includes(item.needle) };
  });
  const categoriesCovered = categories.filter((item) => item.status === "static-covered").length;
  const hooksOk = hooks.filter((item) => item.ok).length;
  return {
    tool: "audit-boundaries",
    scope: "static-only",
    note: "仅静态核对词库覆盖与运行时注入符号存在性，不代表真实桌面交互验收；真实系统对话框、托盘点击/通知、SSH/远程/设备授权、WSL 与登录态设置页仍未验证（docs/testing.md §2.3/§2.5）。",
    categories,
    hooks,
    summary: {
      categoriesTotal: categories.length,
      categoriesCovered,
      hooksTotal: hooks.length,
      hooksOk,
      unreviewedEntries: dicts.main.concat(dicts.renderer).filter((entry) => entry.status === "ai-reviewed").length,
      passed: categoriesCovered === categories.length && hooksOk === hooks.length,
    },
  };
}

export function renderAuditText(report) {
  const lines = [`M4 边界静态审计（${report.scope}）：${report.summary.passed ? "通过" : "未通过"}`];
  for (const item of report.categories) {
    lines.push(`  [${item.status === "static-covered" ? "OK" : "GAP"}] ${item.label}（${item.taskRefs}）：${item.total} 条（${item.unreviewed} 条待人工终审）`);
  }
  lines.push(`  注入符号：${report.summary.hooksOk}/${report.summary.hooksTotal} 存在`);
  lines.push(`  说明：${report.note}`);
  return `${lines.join("\n")}\n`;
}

function parseArgs(argv) {
  const options = { json: false, out: null, help: false };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--json") options.json = true;
    else if (arg === "--help" || arg === "-h") options.help = true;
    else if (arg === "--out") {
      const value = argv[++i];
      if (!value || value.startsWith("--")) throw new Error("选项 --out 缺少参数值");
      options.out = value;
    } else throw new Error(`未知参数：${arg}`);
  }
  return options;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const options = parseArgs(process.argv.slice(2));
    if (options.help) {
      console.log("用法：node scripts/audit-boundaries.mjs [--json] [--out <path>]");
    } else {
      const report = auditBoundaries({ root: ROOT });
      const output = options.json ? `${JSON.stringify(report, null, 2)}\n` : renderAuditText(report);
      if (options.out) {
        const target = path.resolve(process.cwd(), options.out);
        fs.mkdirSync(path.dirname(target), { recursive: true });
        fs.writeFileSync(target, output, "utf8");
        console.log(`已写入边界静态审计：${target}`);
      } else {
        process.stdout.write(output);
      }
      if (!report.summary.passed) process.exitCode = 1;
    }
  } catch (err) {
    console.error(`错误：${err.message}`);
    process.exitCode = 1;
  }
}
