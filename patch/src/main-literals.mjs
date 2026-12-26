// patch/src/main-literals.mjs v1.0.0
// full 模式主进程定点字面量本地化：按主进程词库替换通知标题与托盘状态文案。
// 与运行时钩子互补（Notification 构造不依赖可改写的导出类，状态常量直接拼入菜单标签）；
// 每个目标文件与字面量必须唯一存在，缺失或重复即拒绝写入。

import fs from "node:fs";
import path from "node:path";
import { readEntry } from "./asar.mjs";
import { incompatible } from "./errors.mjs";

const TARGETS = [
  {
    file: "dist/computer/computerTray.js",
    sources: [
      { source: "'An agent needs your confirmation'", en: "An agent needs your confirmation" },
      { source: "'An agent needs your permission'", en: "An agent needs your permission" },
    ],
  },
  {
    file: "dist/computer/desktopTrayController.js",
    sources: [
      { source: "needs_confirmation: 'Needs confirmation'", en: "Needs confirmation" },
      { source: "needs_permission: 'Needs permission'", en: "Needs permission" },
      { source: 'in_control: "You\'re in control"', en: "You're in control" },
      { source: "working: 'Working'", en: "Working" },
    ],
  },
];

function readMainEntries(localesDir) {
  let doc;
  try {
    doc = JSON.parse(fs.readFileSync(path.join(localesDir, "main.json"), "utf8"));
  } catch (err) {
    throw incompatible(`无法读取词库文件：main.json（${err.message}）`);
  }
  return doc.entries || [];
}

function zhOf(entries, en) {
  const hit = entries.find((entry) => entry && entry.en === en && typeof entry.zh === "string" && entry.zh !== en);
  if (!hit) throw incompatible(`主进程词库缺少字面量译文：${en}`);
  if (/['"]/.test(hit.zh)) throw incompatible(`主进程字面量译文含引号，拒绝替换：${en}`);
  return hit.zh;
}

export function applyMainLiterals({ asarBuffer, parsed, localesDir, replace = {} }) {
  const entries = readMainEntries(localesDir);
  for (const target of TARGETS) {
    let text;
    try {
      text = readEntry(asarBuffer, parsed, target.file).toString("utf8");
    } catch {
      throw incompatible(`主进程字面量目标文件缺失：${target.file}`);
    }
    for (const item of target.sources) {
      const zh = zhOf(entries, item.en);
      if (text.split(item.source).length !== 2) {
        throw incompatible(`主进程字面量缺失或重复：${item.en}`);
      }
      text = text.replace(item.source, item.source.replace(item.en, zh));
    }
    replace[target.file] = Buffer.from(text, "utf8");
  }
  return replace;
}
