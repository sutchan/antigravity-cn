# 安装与部署指南

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/install-deploy.md` |
| 版本 | v1.9 |
| 日期 | 2026-12-26 |
| 状态 | 现行（当前版本 1.0.6；`minimal` 与 `full` 模式均可用） |
| 关联文档 | `docs/requirements.md`（FR-09/FR-10）、`docs/architecture.md`、`docs/usage.md`、`docs/faq.md`、`docs/testing.md` |

> **当前状态**：项目版本 `1.0.6`。仓库以 Node.js ESM 源码形式提供命令行工具 `patch/cli.mjs`，需本机 Node.js ≥20，当前仅支持 Windows 10/11 x64 + Antigravity `2.43.1`。`minimal` 模式（官方中文启用 + 渲染层缺口 DOM 翻译）与 `full` 模式（主进程菜单/对话框/托盘/辅助页面汉化）均已可用并完成真实应用隔离回归；测试证据见 `docs/testing.md` §2.1～§2.4，版本历史见 `CHANGELOG.md`。

## 1. 适用范围与部署模型

本项目不是服务端应用，而是运行在用户 Windows 本机上的**本地补丁工具 + 词库**：

- **一次性部署**：用户运行补丁工具，工具备份并改写 Antigravity 安装目录中的 `resources\app.asar`。
- **更新后重部署（重打）**：Antigravity 自动更新会整体替换安装目录，需重新运行工具完成适配重打。
- **可逆卸载**：按备份逐字节还原 `app.asar` 并清理工具数据。

不涉及服务器、数据库、容器或网络服务部署。分发仅通过 GitHub 仓库/Release（不含 Antigravity 官方文件），不发布 npm 公共包。

## 2. 用户侧环境要求

| 项 | 要求 |
| --- | --- |
| 操作系统 | Windows 10/11 x64（支持政策仅覆盖 Windows） |
| Antigravity 版本 | **仅 `2.43.1`**（对应 `manifests/baseline-2.43.1.json` 实测基线）；其他版本返回 `incompatible`（退出码 10）并零写入拒绝 |
| 运行时 | Node.js ≥20（仓库 `package.json` 的 `engines.node`） |
| 安装位置 | 默认 `%LOCALAPPDATA%\Programs\antigravity`；支持 `--install-dir` 指定自定义路径 |
| 数据目录 | 默认 `%LOCALAPPDATA%\antigravity-cn\`；支持 `--data-dir` 指定；含备份 `backup\app.asar`（约 8.69 MB）、`manifest.json`、`logs\patch.log` |
| 权限 | 需要对安装目录与数据目录的写入权限；改写 `app.asar` 可能触发杀软提示或 UAC（见 `docs/faq.md`） |
| 前置状态 | **Antigravity 必须完全退出**（含托盘/后台进程）；检测到运行中会中止写入（退出码 11），不会强杀进程 |
| 系统语言 | 中文（`zh-CN`）系统将自动启用中文界面；英文系统保持官方英文，可在设置中手动切中文 |

## 3. 用户侧安装流程

### 3.1 安装前检查

1. 退出 Antigravity（确认任务管理器中无 `Antigravity.exe`、`language_server.exe` 等残留进程）。
2. 确认 Antigravity 版本为 `2.43.1`（由工具自动检测，版本或哈希不匹配会被拒绝）。
3. 首次安装前无需手工备份：工具会在安装前自动备份 `app.asar` 并记录 SHA-256。

### 3.2 命令行与选项

```bash
node patch/cli.mjs --help          # 查看帮助
node patch/cli.mjs --version       # 查看工具版本（1.0.6）
node patch/cli.mjs diagnose        # 只读诊断：环境、路径、基线、版本、锚点、运行中进程
node patch/cli.mjs install         # 检测、备份并安装补丁
node patch/cli.mjs status          # 只读查询安装状态与哈希
node patch/cli.mjs uninstall       # 校验备份并还原（或清理过期清单）
```

| 选项 | 说明 |
| --- | --- |
| `--install-dir <path>` | 覆盖 Antigravity 安装目录（默认 `%LOCALAPPDATA%\Programs\antigravity`） |
| `--data-dir <path>` | 覆盖补丁工具数据目录（默认 `%LOCALAPPDATA%\antigravity-cn`） |
| `--baseline <path>` | 覆盖适配基线文件（默认仓库 `manifests/baseline-2.43.1.json`） |
| `--mode <minimal\|full>` | 安装模式（默认 `minimal`；`full` 在 `minimal` 基础上增加主进程菜单/对话框/托盘/辅助页面汉化） |
| `--json` | 以 JSON 输出命令结果 |
| `-h, --help` / `-v, --version` | 显示帮助 / 版本 |

退出码：`0` 成功；`1` 用法错误；`2` 内部错误；`10` 不兼容（零写入）；`11` 应用运行中；`12` 校验失败（回滚）；`13` IO 失败；`14` 未安装。

### 3.3 安装步骤与行为

1. 在仓库目录运行 `node patch/cli.mjs install`（或先 `diagnose` 确认基线正常）。
2. 工具执行流程：
   - 读取当前 `app.asar` 哈希并检查已有清单：若当前哈希等于清单 `patchedSha256`，返回 `already-patched` 且零写入；
   - 解析 `app.asar` 内 `package.json` 版本，校验支持政策（`^2\.43\.1$`）与原始哈希基线；
   - 检测 Antigravity 相关进程，运行中则中止（退出码 11）；
   - 生成补丁后 `app.asar`：两种模式均改写 `dist/preload.js`（末尾追加自包含主世界注入装载，内联渲染层脚本，不依赖相对 `require`）并新增 `dist/agy-i18n-core.js`、`dist/agy-i18n-translator.js`；`full` 模式另在 `dist/main.js` 两处锚点追加主进程壳层调用、新增 `dist/agy-i18n-main*.js` 并按 `main.json` 定点替换通知标题与托盘状态字面量；**不修改** `language_server.exe`、`Antigravity.exe`、`app_storage.json` 与用户数据；
   - 以「临时文件 + 哈希校验 + 原子重命名」写入备份、`app.asar` 与 `manifest.json`，任一步失败自动回滚；
   - 成功输出 `结果：patched｜版本：2.43.1`（`--json` 时输出含 `manifest` 的 JSON）。
3. 启动 Antigravity 验证界面语言（见 §3.4）。

示例（真实沙箱实测输出）：

```text
$ node patch/cli.mjs install --install-dir <沙箱> --data-dir <沙箱数据目录> --json
{
  "status": "patched",
  "appVersion": "2.43.1",
  "manifest": {
    "schema": 1,
    "toolVersion": "1.0.6",
    "mode": "minimal",
    "appVersion": "2.43.1",
    "originalSha256": "8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2",
    "patchedSha256": "...",
    "backupSha256": "8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2",
    "modifiedFiles": ["dist/agy-i18n-core.js", "dist/agy-i18n-translator.js", "dist/preload.js"],
    "baselineId": "antigravity-2.43.1-win32-x64",
    "configKeysChanged": []
  }
}
```

### 3.4 模式说明

| 模式 | 内容 | 状态 |
| --- | --- | --- |
| `minimal`（默认） | 启用官方 zh-CN 语言包（L1）+ 主世界 DOM 翻译层（L3，词库 `renderer-extra.json` 197 条） | 可用；已完成真实应用 CDP 沙箱回归 |
| `full` | 在 `minimal` 基础上增加主进程菜单/对话框/托盘/辅助页面（L2）、主进程词条（`main.json` 270 条）与通知/托盘状态字面量替换 | 已实现（合成测试 + 真实 asar 副本沙箱 + 真实应用隔离回归，见 `docs/testing.md` §2.2～§2.3） |

### 3.5 安装后验证

1. 启动 Antigravity，等待首屏加载完成（中文系统可能先短暂显示英文，属已知时序，见 `docs/faq.md`；隔离新 profile 实测稳定为中文约 8.5～12.3 秒，含冷启动）。
2. 确认页面为简体中文（如引导页「欢迎使用 Antigravity / 使用 Google 账号继续 / 使用企业 SSO」或主界面、侧边栏、设置页中文）；`document.documentElement.lang` 为 `zh-CN`。
3. 打开「设置 → 外观 → 语言」应显示「简体中文」且可切换。
4. 确认登录、会话、项目、终端、文件操作、更新检查等核心功能正常；`status` 显示 `patched` 且 `backupIntact: true`。
5. `minimal` 模式下主进程菜单/对话框/托盘仍为英文，属模式差异（使用 `--mode full` 可覆盖）；已登录设置页交互、真实系统对话框、托盘点击等未验证边界见 `docs/testing.md` §2.3。

### 3.6 最近一次操作被中断时

- 若安装/卸载过程中断电、蓝屏或文件被占用：重新运行 `node patch/cli.mjs status` / `diagnose` 检查状态；临时文件与原子替换保证不会留下半补丁文件。若状态异常，执行 `node patch/cli.mjs uninstall` 还原（还原前校验备份哈希）。

## 4. 更新后重打与卸载还原

### 4.1 应用更新后重打

1. 退出 Antigravity（更新安装完成后通常已退出，仍请确认）。
2. 重新运行 `node patch/cli.mjs install`：
   - 若存在旧清单且当前文件与 `patchedSha256` 不同，进入 `repatch-after-update`：先校验新文件版本与基线/锚点，通过后以新版原文件刷新备份并重打（`fromVersion` 记录旧版本）；
   - 若新版不在支持范围或锚点缺失，返回 `incompatible` 并**零写入拒绝**（退出码 10），保留原文件与旧备份，提示等待适配。
3. 启动 Antigravity 复查界面。

### 4.2 卸载与还原

1. 退出 Antigravity。
2. 运行 `node patch/cli.mjs uninstall`：
   - 无清单：退出码 14（`未安装`）；
   - 当前哈希等于清单 `patchedSha256`：校验备份哈希后逐字节还原，校验恢复后哈希等于 `originalSha256`，清理清单与备份，返回 `restored`；
   - 当前哈希 ≠ `patchedSha256`（应用已被更新替换）：**仅清理过期清单与备份**，不覆盖新版文件，返回 `cleanup-only`；
   - 备份缺失或哈希不符：退出码 12，拒绝还原；
   - 还原异常时自动回滚到补丁状态。
3. 汉化不触碰用户会话/项目/登录态与 `app_storage.json`，无需处理用户数据。按需删除工具数据目录。

## 5. 备份、清单与日志

| 数据 | 默认路径（位于安装目录之外） | 说明 |
| --- | --- | --- |
| 原始文件备份 | `%LOCALAPPDATA%\antigravity-cn\backup\app.asar` | 原版 `app.asar` 副本，还原前校验 SHA-256 |
| 恢复清单 | `%LOCALAPPDATA%\antigravity-cn\manifest.json` | 记录 `schema / toolVersion / mode / appVersion / originalSha256 / patchedSha256 / backupSha256 / modifiedFiles / baselineId / fromVersion / configKeysChanged / patchedAt` |
| 操作日志 | `%LOCALAPPDATA%\antigravity-cn\logs\patch.log` | 仅记录操作、状态与哈希，不写入应用日志目录，不含账号/Cookie/Token |

**注意**：

- 不要手工删除工具数据目录中的备份与清单；否则将无法校验安装状态或执行还原。
- 应用自动更新会替换安装目录内文件，但不会清理安装目录之外的备份与清单；更新后按 §4.1 重打即可。

## 6. 开发者环境搭建

### 6.1 环境与命令

1. 获取仓库（GitHub 仓库 `antigravity-cn`）：`git clone <仓库地址> && cd antigravity-cn`。
2. 安装 Node.js ≥20；项目无第三方运行时依赖，无需 `npm install`。
3. 常用命令：

```bash
npm run validate   # 校验 locales/zh-CN/ 四份词库（结构、占位符、术语、白名单）
npm test           # 运行 tests/*.test.mjs（24 套件 / 71 用例）
npm run check      # validate + check:version + check:boundaries + test（全量门禁）
node patch/cli.mjs --help
```

4. 使用 VS Code 打开仓库根目录的 `antigravity-cn.code-workspace`；修改前阅读 `docs/development.md` 与 `docs/usage.md` §4。
5. 临时脚本、取证输出与截图一律放 `.tmp/`（已 gitignore，任务结束清理），不得写入仓库根目录。
6. 应用原始文件属第三方软件，**不得提交进仓库**；`manifests/` 只记录哈希与锚点等元数据。

### 6.2 沙箱验证要求（M1 起沿用，M4 修正）

验证或开发补丁时**禁止直接改动真实 Antigravity 安装目录与真实用户数据**：

1. 完整复制安装目录到 `.tmp/` 下的沙箱路径；
2. 启动沙箱 `Antigravity.exe` 时**必须同时隔离** `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 与 `--user-data-dir`：仅隔离 `APPDATA`/`LOCALAPPDATA`/`--user-data-dir` 不够，应用语言服务器会通过 `--app_data_dir antigravity` 读写 `%USERPROFILE%\.gemini\antigravity`（`daemon\hub_<port>.json`、`conversation_summaries.db` 等）；M4 首次未隔离 `USERPROFILE` 的沙箱启动曾在真实 `.gemini` 留下文件（已记录为已知坑，见 `docs/STATE.md`）；
3. 真实 Antigravity 正在运行时，按进程名的进程检测会阻止安装/卸载沙箱副本（退出码 11，符合 T-PAT-07 预期）；沙箱自动化测试可通过 `main(argv, deps)` 注入空进程检测，不增加 CLI 绕过开关，且 `--install-dir` 必须指向沙箱副本；
4. 记录真实安装目录关键文件哈希（`Antigravity.exe`、`resources\app.asar`、`resources\bin\language_server.exe`），验证结束后复核未变化；
5. 自动化断言与截图摘要写入文档或测试断言，临时文件清理出 `.tmp/`。

详细测试方法见 [`docs/testing.md`](testing.md)。

### 6.3 已落地工具链

- 补丁工具：Node.js ESM（`patch/cli.mjs` + `patch/src/` 模块），无 GUI；词库校验脚本 `scripts/validate-locales.mjs` + 拆分模块；
- 测试：`tests/` 下自动化测试（24 套件 / 71 用例：词库校验、翻译核心、运行时契约、补丁生命周期、回滚与配置键保护、注入合成沙箱与 `full` 模式主进程壳层/字面量、中低危加固与边界审计/词库审校工具）；版本一致性检查脚本 `scripts/check-version.mjs`（`npm run check:version`）、M4 边界静态审计 `scripts/audit-boundaries.mjs`（`npm run check:boundaries`）与词库人工终审工具 `scripts/review-lexicon.mjs`（`npm run review:lexicon`）；GitHub Actions CI 已建立（`.github/workflows/ci.yml`：`windows-latest` / Node 20 运行 `npm run check` 与 CLI 版本核对，详见 `docs/testing.md` §10）；
- 词库与基线：`locales/zh-CN/`、`manifests/baseline-2.43.1.json`；
- 运行时注入：`patch/runtime/`（`renderer.js` 入口、`renderer-flags.js`、`renderer-dom.js`、`agy-i18n-core.js`、`translator.js`，以及 `full` 模式主进程壳层 `agy-i18n-main.js`/`main-menu.js`/`main-shell.js`；`patch/src/main-literals.mjs` 负责主进程定点字面量替换）。

## 7. 发布流程（当前 1.0.6 口径）

1. **版本号**：`VERSION` 与 `package.json` 为 `1.0.6`（历史版本的标签与发布说明见 GitHub Releases）。
2. **变更记录**：发布前在 `CHANGELOG.md` 将 `[Unreleased]` 内容归档为对应版本小节（`[1.0.3]` 及更早小节保留）。
3. **发布前门禁**：
   - `npm run check` 全绿（当前 24 套件 / 71 用例，含 `check:version` 与 `check:boundaries`）；
   - `npm run build:patch` 全绿（`minimal`/`full` 合成夹具构建校验 + CLI 生命周期验证，输出 `dist/build-report.json` 与源码 zip）；
   - 补丁生命周期全量回归通过（安装/幂等/更新重打/不兼容拒绝/逐字节还原/进程占用中止/cleanup-only）；
   - 真实应用隔离沙箱回归通过并记录证据（`minimal` §2.1、`full` §2.3，asar 副本生命周期 §2.2）；
   - 文档同步更新（本文、`docs/usage.md`、`docs/faq.md` 等）。
4. **自动化**：`.github/workflows/ci.yml` 在 push/PR 时执行门禁与构建验证并上传产物；推送 `v<VERSION>` 标签后 `.github/workflows/release.yml` 校验标签与 `VERSION` 一致，自动创建/更新 Release 并上传 `dist/antigravity-cn-v<版本>-source.zip` 与 `dist/build-report.json`。
5. **发布物**：仓库源码 / GitHub Release 源码压缩包与构建报告（不含 Antigravity 官方文件、不含官方 zh-CN 词条）、发布说明与免责声明。
6. **许可与渠道（已定稿）**：代码与自译补充词库采用 **MIT** 许可（见根目录 `LICENSE`）；仅通过 **GitHub 仓库/Release** 分发，不发布 npm 公共包。
7. **支持政策（已定稿）**：仅支持 **Windows 10/11 x64 + Antigravity 2.43.1**；其他版本由工具拒绝并等待适配。
8. **分发声明**：必须包含「与 Google 无关、不提供破解、仅本地展示层汉化、遵守 Google 条款、不包含官方词条与程序文件」的免责说明。

## 8. 升级与回滚策略

| 变更类型 | 升级方式 | 回滚方式 |
| --- | --- | --- |
| Antigravity 自动更新 | 更新后运行 `node patch/cli.mjs install` 重打（当前仅支持 2.43.1，其他版本将被拒绝） | 更新后直接为原版；或 `uninstall` 清理过期清单（cleanup-only） |
| 补丁工具升级 | 更新仓库源码后直接运行新版本 `install`（已打补丁返回 already-patched 零写入） | `node patch/cli.mjs uninstall` 还原后用旧版重装 |
| 补充词库更新 | 更新仓库词库后需重新安装/重打使注入脚本内联新词库（内联内容随 asar 更新） | `uninstall` 还原后重装旧版 |
| 补丁异常/应用异常 | 退出应用 → `node patch/cli.mjs diagnose` | `node patch/cli.mjs uninstall` 按备份逐字节还原并校验 SHA-256 |
| 回滚失败 | — | 工具返回退出码 12 并尽量自动回滚到补丁状态；按备份文件与清单手工排查（不要直接覆盖 `app.asar`） |

## 9. 部署检查清单

- [ ] Windows 10/11 x64，Node.js ≥20
- [ ] Antigravity 版本为 `2.43.1`（`diagnose` 显示基线存在、版本 2.43.1、锚点正常）
- [ ] Antigravity 已完全退出（运行中安装将返回退出码 11）
- [ ] 工具数据目录可写，备份与清单位于安装目录之外（默认 `%LOCALAPPDATA%\antigravity-cn\`）
- [ ] 安装前原始 `app.asar` SHA-256 已记录（`8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`）
- [ ] 安装后 `status` 为 `patched` 且 `backupIntact: true`
- [ ] 安装后应用可正常启动，页面为简体中文，登录/会话/更新检查正常
- [ ] 无需保留汉化时可按 §4.2 完整还原至逐字节一致

## 10. 落地页部署（Vercel）

项目根目录的 `vercel.json` 将 `landing/` 指定为静态输出目录，无需构建命令与外部依赖。

1. 在 Vercel 导入本仓库，Framework Preset 选择 **Other**，`Root Directory` 保持仓库根；`Output Directory` 由 `vercel.json` 自动设为 `landing`，无需设置 Build Command。
2. 或使用 CLI 在仓库根执行 `vercel --prod` 部署。
3. 落地页为纯静态资源（`index.html`、`styles.css`、`app.js`），不加载外部脚本/字体/CDN；页面展示的版本号随 `VERSION` 同步更新（当前 `1.0.6`）。
4. `npm test` 中的 `tests/landing.test.mjs` 检查部署配置、版本口径、关键命令与无外部资源依赖。
