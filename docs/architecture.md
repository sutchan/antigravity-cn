# 架构设计说明

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/architecture.md` |
| 版本 | v2.3 |
| 日期 | 2027-01-01 |
| 状态 | 现行（`minimal` 与 `full` 模式均已按本文实现；当前版本 2.0.5，Rust 重构） |
| 关联文档 | `docs/requirements.md`、`docs/m1-feasibility.md`、`docs/application-analysis.md`、`docs/glossary.md` |
| 基线版本 | Windows 版 Antigravity `2.43.1`（Electron `44.9.1`） |

> **实现摘要（2.0.5）**：单一 Rust 二进制 `agcn`（库 `antigravity_cn`，`src/lib.rs` 统一声明模块），依赖 `serde`/`serde_json`/`sha2`/`regex`/`flate2`；补丁命令 `install/uninstall/status/diagnose`，工具命令 `validate/check-version/audit-boundaries/review-lexicon/build-patch/check-official`；词库、基线、运行时脚本通过 `include_str!` 在编译期内嵌。`minimal` 改写 `dist/preload.js` 并新增 `dist/agy-i18n-core.js`/`agy-i18n-translator.js`，`full` 另在 `dist/main.js` 两处锚点注入 `dist/agy-i18n-main.js` 并新增 `main-menu.js`/`main-shell.js`，由 `src/main_literals.rs` 定点替换通知标题与托盘状态字面量；不改写 `app_storage.json`。数据目录默认 `%LOCALAPPDATA%\antigravity-cn\`（`backup\app.asar`、`manifest.json`、`logs\patch.log`），退出码 0/1/2/10/11/12/13/14；词库 `locales/zh-CN/` 在构建期内联进注入脚本，不远程加载。测试证据见 `docs/testing.md`。

## 1. 设计目标与约束

**目标**：在 Windows 上提供完整、稳定、可逆、可随版本重打的 Antigravity 简体中文界面，覆盖官方 zh-CN 语言包、Electron 主进程壳与渲染层缺口文案；最大化复用官方 7,577 条 zh-CN 词条，仅对缺口增量自译。

**硬约束**：

1. **可逆**：卸载后安装目录文件与安装前逐字节一致（SHA-256 对齐），对用户配置的改动可精确回滚且不误删原有键。
2. **失败安全**：任何注入或加载失败均静默回退英文界面，不得导致白屏或启动失败。
3. **不碰敏感面**：不修改 `language_server.exe`、不绕过登录/鉴权、不改网络请求与遥测，不收集或外传任何用户数据。
4. **更新兼容**：自动更新会整体替换安装目录，补丁必须可被识别、可重打、对不兼容版本零写入拒绝。
5. **零远程加载**：运行时禁止从网络加载词库或脚本。

## 2. 总体架构

系统由五个逻辑层组成：

| 层 | 职责 | 载体 | 状态 |
| --- | --- | --- | --- |
| L1 官方 i18n 启用层 | 让官方 `enable-i18n` 生效，启用官方 zh-CN 语言包与语言设置项 | `dist/preload.js` 追加注入 + 主世界 `WebSocket` hook | M1 已验证 |
| L2 主进程中文壳层 | 翻译菜单、对话框、托盘、辅助 HTML 页面 | `dist/main.js` 锚点调用 + 新增 `dist/agy-i18n-main.js`/`agy-i18n-main-menu.js`/`agy-i18n-main-shell.js` + 主进程定点字面量替换 | M3 已实现（合成夹具 + 真实 asar 副本沙箱 + 真实应用隔离回归，见 `docs/testing.md` §2.1～§2.3） |
| L3 渲染层缺口层 | 替换官方词条未覆盖的硬编码 UI 文案与属性 | 主世界 DOM 翻译层（`MutationObserver` + 词典 + 跳过规则） | M1 已验证机制；词库 M2 |
| L4 词库数据层 | 保存增量中文词库、术语与校验配置 | `locales/zh-CN/`（四份词库，`src/locale_validate.rs` 静态校验） | M2 已落地 |
| L5 生命周期管理层 | 检测、备份、安装、还原、重打、诊断与日志 | `agcn` Rust 二进制（`src/cli.rs` 编排 + `src/install.rs`/`uninstall.rs`/`inspect.rs`/`manifest.rs` 等模块） | M3 `minimal` 与 `full` 均已落地；v2.0.0 以 Rust 重写 |

```text
                        ┌──────────────────────────────┐
                        │  L5 补丁工具 CLI（agcn，Rust）│
                        │ 检测 / 备份 / 安装 / 还原 /   │
                        │ 重打 / diagnose / 日志       │
                        └──────────────┬───────────────┘
                                       │ 原子写入 + SHA-256 校验
                                       ▼
┌────────────────────────────────────────────────────────────────────┐
│ Antigravity 安装目录 %LOCALAPPDATA%\Programs\antigravity            │
│  Antigravity.exe（不改）    resources\bin\language_server.exe（不改）│
│  resources\app.asar（唯一补丁面）                                   │
│    ├─ dist/preload.js             → 追加主世界注入装载                  │
│    ├─ dist/main.js                → 早锚点 install() / 菜单锚点 applyMenu() │
│    ├─ dist/agy-i18n-main.js       → 新增主进程壳层入口（内联 main.json） │
│    ├─ dist/agy-i18n-main-menu.js  → 菜单/托盘钩子                       │
│    ├─ dist/agy-i18n-main-shell.js → 对话框/辅助页面/预配状态钩子        │
│    └─ dist/computer/*.js          → 通知标题/托盘状态字面量替换         │
└────────────────────────────────────────────────────────────────────┘
                                       │ 启动时执行
                                       ▼
  Electron 主进程（main.js）
    ├─ install()（早期锚点）：包装 Menu/Tray/dialog/BrowserWindow/contents
    └─ setupApplicationMenu(url) 后 → applyMenu()
         └─ 读取当前菜单 → 翻译 label/sublabel → Menu.buildFromTemplate + setApplicationMenu 重建

  Hub 渲染进程（preload.js → 主世界）
    ├─ L1 WebSocket hook：仅向本地 GetMendelFlags 的 data 帧补入
    │      {keyString:"enable-i18n", disabled:false}
    │      → 官方 i18n 框架启用 → 加载 /i18n/zh-CN.json（7,577 条）
    └─ L3 DOM 翻译层：首轮遍历 + MutationObserver
           → 精确匹配补充词典（文本节点 / placeholder / title / aria-label / alt）
           → 命中替换并保留首尾空白；跳过规则保护代码与用户内容
```

## 3. 补丁面与注入设计

### 3.1 补丁面边界

| 文件 | 是否改写 | 原因 |
| --- | --- | --- |
| `resources\app.asar` | **是（唯一改写对象）** | 主进程与 preload 所在，包小（约 8.69 MB），适合锚点式改写并可备份还原 |
| `resources\bin\language_server.exe` | 否 | 约 256 MB Go 单文件，内嵌 UI 与后端；内嵌资源为非标准拼接压缩包（EOCD 后仍残留约 27 MB，标准库无法直接枚举/替换条目，解包重写链路不可靠），叠加更新频繁、改写风险高、杀软敏感，故不改（实证见 `docs/application-analysis.md` §1.3.1） |
| `Antigravity.exe` | 否 | Electron 主程序约 246.7 MB，默认菜单标签硬编码其中，但改二进制风险过高；改由主进程运行时重建菜单 |
| `app_storage.json` | 否 | 不改写用户配置、不写入 `customFlagOverrides` 与 `agy.locale`（见 §3.2） |
| 用户会话/项目数据（`%USERPROFILE%\.gemini\`） | 否 | 汉化不触碰会话、项目与登录态 |

### 3.2 官方 zh-CN 启用（L1）

- **机制**：Hub 渲染进程通过本地 WebSocket（`ws://127.0.0.1:<port>/connect-websocket`）调用语言服务器 `GetMendelFlags`；渲染层按 `experimentConfig.experiments` 的 `keyString` 判定实验开关。
- **注入点**：`dist/preload.js` 末尾追加装载代码，复用官方已有的 `webFrame.executeJavaScript` 把 hook 安装到主世界，在应用脚本执行前包装 `window.WebSocket`：
  - 保留原生 `prototype` 与静态常量；拦截每个实例的 `message` 监听与 `onmessage` 访问器；
  - 仅当入站字符串帧可解析为 `type === "data"` 且 `payload.experimentConfig` 为对象时，向 `payload.experimentConfig.experiments` 追加/修正 `{keyString:"enable-i18n", disabled:false}`，再以 `MessageEvent` 回调原处理器；未命中帧原样通过；
  - 防重复标记（如 `window.__agyI18nExperimentHook`），全量 `try/catch`，`executeJavaScript` Promise 追加 `.catch(() => {})`。
- **明确不采用**：
  - 不注入 `enable-developer-mode`、不开启 `devMode`（否则暴露开发者设置）；
  - 不写 `jetski.developer.customFlagOverrides`（该路径依赖 `devMode` 或 `enable-developer-mode` 才生效）；
  - 不写 `localStorage['agy.locale']`（实测无效，i18n 从 storageService 读取）。
- **语言解析**：保持官方优先级 `?locale=` → `agy.locale` → `__APP_CONFIG__.locale` → 系统语言 → `en`；系统为中文时自动选 `zh-CN`（官方 `autoSwitchMode: "post_tos"`）。设置 → 外观 → 语言（`appearance-language`）随 i18n 启用自动可见。
- **兼容预留**：若未来版本改用 fetch 传输 `GetMendelFlags`，按同思路包装 `window.fetch` 拦截响应 JSON（本期未实现）。

### 3.3 主进程中文壳层（L2）

- **菜单与托盘（M3 已实现）**：`runtime/main-menu.js` 包装 `Menu.buildFromTemplate`、`Menu.setApplicationMenu`、`Tray.prototype.setToolTip`、`Tray.prototype.setContextMenu`。
  - `applyMenu()` 读取当前应用菜单并递归转为模板，翻译 `label`/`sublabel` 后 `Menu.buildFromTemplate` + `Menu.setApplicationMenu` 重建；仅 role 无 label 项按 `ROLE_LABELS` 翻译并保留 `role/enabled`；
  - 保留 `type/id/accelerator/icon/enabled/visible/checked/click/submenu`；已翻译项点击时临时换回英文 `label` 并在 `finally` 恢复，避免依赖英文 label 查找的逻辑失效，同时避免 `Proxy` 包装 Electron 原生 `MenuItem` 触发 `Illegal invocation`；
  - `setApplicationMenu` 重入保护与异常回退（失败保留官方原菜单）；`buildFromTemplate` 对异步追加项（如 WSL 菜单）同样生效；
  - 托盘提示按 `tray.tooltip.format` 括号模板翻译，上下文菜单原地翻译 `label`/`sublabel`。
- **对话框与辅助页面（M3 已实现）**：`runtime/main-shell.js` 包装 `dialog.showErrorBox/showMessageBox/showMessageBoxSync/showOpenDialog/showSaveDialog`，翻译 `title/message/detail/buttonLabel/buttons` 并保留 `defaultId/cancelId/properties` 等语义（不修改调用方原对象）；对 `BrowserWindow.prototype.loadURL`、`web-contents-created` 与 `webContents.getAllWebContents()` 的 `data:text/html` 页面按词库翻译 HTML 文本/属性并写入 `<html lang="zh-CN">`（保留 `<style>`/`<script>`）；包装 `webContents.executeJavaScript` 翻译预配浮层写入 `#status` 的动态状态文本。
- **主进程定点字面量（M3 已实现）**：`src/main_literals.rs` 在构建期按 `main.json` 替换 `dist/computer/computerTray.js` 通知标题（确认/授权）与 `dist/computer/desktopTrayController.js` 的托盘状态显示常量，目标文件/字面量缺失或重复即 `incompatible` 拒绝写入。
- **注入锚点与降级**：`dist/main.js` 早锚点 `const electron_1 = require("electron");` 后追加 `install()`，`setupApplicationMenu(url)` 调用锚点后追加 `applyMenu()`；两锚点必须各唯一出现，已含注入标记时拒绝重复补丁；所有钩子 `try/catch` 包裹，异常时回退原调用，不阻断应用启动。

### 3.4 渲染层缺口层（L3）

- DOM 翻译层与 L1 共用主世界脚本：
  - 首轮遍历 `document.body` 文本节点与 `placeholder/title/aria-label/alt` 属性，对去空白后精确匹配词典的字符串替换并保留首尾空白；
  - `MutationObserver`（`childList/characterData/attributes`）覆盖 React 后续渲染与动态提示；
  - 跳过 `SCRIPT/STYLE/NOSCRIPT/TEXTAREA/CODE/PRE`、`contenteditable="true"`、`[data-agy-i18n-skip]`，以及聊天消息区/输入区/代码块等用户内容区域；
  - 仅处理含 ASCII 字母的文本，命中失败原样返回（O(1) 字典查找）；防重复标记 + 异常隔离。
- 带变量/插值的动态句（如 `Current parameter: X`）在 M2 以模板/正则规则扩展，默认不启用宽泛匹配，以免误译用户内容。
- 不采用拦截 `chrome.i18n.getMessage` 作为主方案：静态消息 ID 已 100% 存在于官方目录，硬编码 JSX 不经过该函数。

### 3.5 词库加载（L4）

- 词库位于仓库 `locales/zh-CN/`（`renderer-extra.json`、`main.json`、`glossary.json`、`whitelist.json`），由 `src/locale.rs` 以 `include_str!` 在**编译期**内嵌进二进制，并在 `src/inject_build.rs` 构建补丁时内联进注入脚本（词典 JSON 字面量随 `app.asar` 一起写入），运行时不读取外部词库文件、更不远程加载。
- `minimal` 模式内联渲染层词库（`renderer-extra.json`）；`full` 模式把主进程词条（`main.json` 270 条）内联进 `dist/agy-i18n-main.js` 并用于运行时钩子与定点字面量替换。词库字段与校验规则见 `docs/m2-dictionary.md` §2 与 `docs/requirements.md` FR-08；静态校验实现见 `src/locale_validate.rs`（`agcn validate`）。

## 4. 补丁生命周期与状态机（L5）

### 4.1 清单字段（`src/manifest.rs` 定稿结构）

```json
{
  "schema": 1,
  "toolVersion": "2.0.5",
  "mode": "minimal",
  "appVersion": "2.43.1",
  "originalSha256": "…",
  "patchedSha256": "…",
  "backupSha256": "…",
  "backupFile": "backup/app.asar",
  "modifiedFiles": ["dist/agy-i18n-core.js", "dist/agy-i18n-translator.js", "dist/preload.js"],
  "baselineId": "antigravity-2.43.1-win32-x64",
  "fromVersion": null,
  "configKeysChanged": [],
  "patchedAt": "2026-12-29T…"
}
```

字段由 `build_manifest()` 生成并经 `validate_manifest()` 校验：`schema` 固定为 `1`；`mode` 取值 `minimal`/`full`；`fromVersion` 仅在重打时记录旧版本；`configKeysChanged` 在 `minimal` 模式为空数组。

### 4.2 状态与转移

| 当前情形 | 操作 | 识别结果 | 行为 |
| --- | --- | --- | --- |
| 原版文件，版本/哈希匹配适配表 | install | patched | 备份原文件 → 原子写入补丁 → 写清单 |
| 当前哈希 = 清单 `patchedSha256` | install | already-patched | 不写入任何文件 |
| 更新后新版原版文件（旧清单仍在） | install | repatch-after-update | 以新原版刷新备份 → 重新打补丁（记录 from → to 版本） |
| 版本未知或锚点缺失 | install | incompatible | 零写入拒绝，保留原文件与备份，提示适配 |
| 当前哈希 = 清单 `patchedSha256` | uninstall | restored | 校验备份哈希后还原，逐字节一致 |
| 当前文件已被更新替换（哈希 ≠ `patchedSha256`） | uninstall | cleanup-only | 只清理过期清单与备份，**禁止**用旧备份覆盖新版文件 |
| Antigravity 进程运行中 | install/uninstall | aborted | 明确提示并中止写入，不强杀进程 |

### 4.3 写入与备份安全

- **备份与清单位置**：位于安装目录之外（默认 `%LOCALAPPDATA%\antigravity-cn\`），避免自动更新整体替换安装目录时丢失。
- **原子写入**：`src/atomic.rs` 独占创建临时文件（`create_new`）→ `sync_all` → rename 替换；任意步骤失败自动回滚，不产生半补丁状态。
- **哈希校验**：安装前校验原始文件哈希与适配表；还原前校验备份哈希；还原后校验 SHA-256 与原始一致。
- **锚点策略**：仅依赖少量稳定锚点（`dist/main.js` 的 `setupApplicationMenu(url)` 调用、`dist/preload.js` 末尾追加、新增独立模块），不做大段压缩代码逐字匹配；锚点缺失即 `incompatible`。
- **幂等**：重复安装/卸载不累加修改、不破坏备份；二次安装前先校验原备份完好。
- **进程检测**：`src/process_check.rs` 调用 `%SystemRoot%\System32\tasklist.exe` 枚举进程（失败按 IO 失败处理，不放行），测试可注入空 lister。
- **日志与退出码**：日志写入工具数据目录（`logs\patch.log`，脱敏，不写应用日志目录）；退出码定义见 `src/errors.rs` 与 `agcn --help`（0 成功；1 用法；2 内部错误；10 不兼容；11 应用运行中；12 校验失败；13 IO 失败；14 未安装）。

## 5. 补充词库结构（M2 已落地）

### 5.1 条目分类

| 类别 | 标识方式 | 使用方 |
| --- | --- | --- |
| 渲染层缺口覆盖项 | 稳定标识（英文原文键或官方消息 ID）→ 中文译文；支持白名单与跳过规则 | L3 DOM 翻译层 |
| 主进程文案 | 模块化键（如 `menu.newWindow`、`dialog.quit.title`、`tray.agent.running`） | L2 主进程模块 |
| HTML 模板文案 | 按页面分组的键 + 模板语言属性 | L2 向导/遮罩/断连/授权页 |

### 5.2 必备字段（FR-08）

每条词条至少包含：**键、英文原文、中文译文、模块/位置、审校状态**，可选备注（覆盖官方词条时必须写明原因）。

### 5.3 约束与校验规则

- 键唯一且非空；译文非空；除白名单外译文不得与英文相同；
- 占位符/变量集合与英文一致（如 `{name}`、`{count}`、`$LOCALE$`、`$1`）；
- 不引入非法控制字符，不残留明显未翻译整句；
- 术语优先在官方 `zh-CN.json` 中检索沿用；无对应时按 `docs/glossary.md` 自译并登记；
- 官方词条升级时，工具能检测 `zh-CN.json` 键变化并报告受影响的自定义覆盖项（FR-08）；
- 官方词条**不随工具打包**，运行时读取用户本机原文件（合规要求）。

## 6. 失败降级链路

| 故障点 | 降级行为 |
| --- | --- |
| preload 注入装载失败 / `executeJavaScript` 被拒 | Promise 捕获吞掉错误，应用以原版英文启动 |
| WebSocket hook 异常或帧结构不符 | 原样回调原帧，官方 i18n 保持默认关闭 |
| `/i18n/zh-CN.json` 请求失败 | 官方框架回退 `en`（保持官方行为，不白屏） |
| DOM 翻译层异常 | try/catch 隔离，页面继续渲染，未翻译文案保持英文 |
| 主进程菜单重建异常 | 捕获后保留官方原菜单（英文），不影响窗口与功能 |
| 补丁安装中断 / 写入失败 | 临时文件 + 原子替换 + 回滚；可重新执行或卸载还原 |

## 7. 安全、隐私与合规设计

- 注入脚本仅处理本机回环 `127.0.0.1` 上 LS 返回的 `GetMendelFlags` 帧，不发起/篡改任何外部网络请求，不涉及 Cookie、Token、认证数据。
- 不收集、不上传遥测；不注入远程脚本；词库随本地安装包分发。
- 备份哈希与还原校验防止文件损坏；不触碰用户会话、项目与登录态。
- 免责声明：与 Google 无关，不提供破解/去限制；官方 zh-CN 词条不随工具再分发；如官方条款不允许再分发，则工具仅在用户本机读取官方词条，补充词库以自译为主（需求文档 NFR 合规提示）。

## 8. 目录结构与技术栈

**仓库现状（2.0.5）**：

```text
Cargo.toml / Cargo.lock  # Rust 包清单与锁定依赖（serde / serde_json / sha2 / regex / flate2）
src/           # Rust 源码：main.rs/lib.rs 入口、cli.rs 命令编排（拆分 cli_args/cli_core/cli_error/cli_tools）、补丁核心（asar/asar_pack/atomic/baseline/build_patch + build_patch_source/build_patch_assert/build_patch_verify/check_version/errors/fixtures/hash/inject_build + inject_main/inject_patch/inspect/install + install_validate/install_rollback/logger/main_literals/manifest + manifest_validate/paths/process_check/time/uninstall/zip）与工具模块（audit + audit_const/audit_text/locale/locale_validate + common/dict/glossary/whitelist/whitelist_more/review_lexicon + review_lexicon_data/review_lexicon_md/js_sanity + js_sanity_scan）
runtime/       # 注入脚本（renderer.js、renderer-flags.js、renderer-dom.js、translator.js、translator-html.js、agy-i18n-core.js、agy-i18n-main.js、main-menu.js、main-shell.js），编译期内嵌
locales/zh-CN/ # 补充词库、术语表与白名单（renderer-extra/main/glossary/whitelist），编译期内嵌
manifests/     # 应用版本适配基线（baseline-2.43.1.json：哈希、大小、锚点），编译期内嵌
tests/         # Rust 集成测试（15 个文件 / 72 用例）、公共夹具与合成 asar 夹具
docs/          # 项目文档
landing/ + vercel.json # Vercel 静态落地页与部署/安全头配置
.tmp/          # 会话级临时/取证目录（已 gitignore，不入库）
```

**技术栈**：Rust（edition 2021，`rust-version = "1.80"`），单一二进制 `agcn` 同时作为库 `antigravity_cn` 供集成测试调用；第三方依赖仅 `serde`、`serde_json`（`preserve_order`）、`sha2`、`regex`、`flate2`（`rust_backend`，用于 zip 打包）。`dist/**` 下的应用侧注入产物仍是 JavaScript（应用本身为 Electron，必须由 JS 执行）；脚本结构校验由 `src/js_sanity.rs` 完成。`full` 模式主进程壳层模块（`runtime/agy-i18n-main.js`、`main-menu.js`、`main-shell.js`）与字面量替换模块（`src/main_literals.rs`）已接入构建编排。CI 在 `windows-latest` 上使用 Rust stable 执行 `cargo fmt`/`cargo clippy`/`cargo test` 与 `agcn build-patch`。

## 9. 版本适配与扩展

- **适配表**：`manifests/` 按应用版本记录支持状态、文件哈希与注入锚点；安装/重打时逐项校验。
- **新版本适配流程**：提取新版 `app.asar` → 比对锚点与目标字面量 → 更新适配表与词库覆盖项 → 沙箱回归 → 发布适配更新。
- **官方直接开启 `enable-i18n` 时**：检测到官方已启用则退化为「只补缺口」，不重复注入（需求文档 §9）。
- **平台扩展**：架构按平台无关设计，但 macOS/Linux 适配不在本期验收范围；`app.asar` 路径与菜单差异需另行适配。
- **范围外**：Swarm 实验页面、`language_server.exe` 后端输出、旧版 Antigravity IDE（需求文档 §1.3、§3）。

## 10. 需求追溯

| 需求 | 架构落点 |
| --- | --- |
| FR-01 官方语言包启用 | §3.2 WebSocket hook 注入 `enable-i18n` |
| FR-02 语言偏好与切换 | §3.2 保持官方解析顺序与 `agy.locale`，不覆盖用户选择 |
| FR-03 渲染层缺口汉化 | §3.4 DOM 翻译层 + §5 渲染层覆盖词库 |
| FR-04 原生菜单汉化 | §3.3 菜单重建模块 |
| FR-05 系统对话框与提示 | §3.3 锚点式字面量替换（M3） |
| FR-06 托盘与后台提示 | §3.3 托盘文案替换（M3） |
| FR-07 辅助页面与向导模板 | §3.3 HTML 模板中文化（M3） |
| FR-08 补充词库与术语治理 | §5 词库结构与校验规则 |
| FR-09 安装/卸载/还原 | §4 生命周期、备份与原子写入 |
| FR-10 自动更新兼容 | §4.2 状态机与 §9 适配表 |
| FR-11 诊断与日志 | §4.3 日志约定（已实现 `diagnose` 命令） |
| FR-12 注入策略约束 | §3.2、§3.4、§6 降级与安全 |

## 11. 待定决策

~~以下事项尚未拍板~~ **2026-12-28 已全部确认**（见 `docs/requirements.md` §0 与 §10）：

1. 图形界面/包装脚本：**不提供**，维持 CLI（当前为单一 Rust 二进制 `agcn`）。
2. 守护模式：**不提供**，更新后由用户手动运行 `install`（已有 `repatch-after-update` 检测与提示）。
3. 词库审校流程与责任人：采用「抽查确认后统一改标 `reviewed`」流程，待用户完成抽查确认（见 `docs/TASKS.md` T-M2-01）。

已定稿事项（发布与分发渠道、许可、支持政策、工具数据目录、清单 schema、词库文件名与退出码）见 `docs/requirements.md` §0 与上方实现摘要。
