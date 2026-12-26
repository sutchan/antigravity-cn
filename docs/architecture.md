# 架构设计说明

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/architecture.md` |
| 版本 | v1.1 |
| 日期 | 2026-12-26 |
| 状态 | 现行（基于 M1 已验证选型；`minimal` 模式已按本文实现并通过真实应用 CDP 回归；`full` 模式待实现；实现现状见下方说明） |
| 关联文档 | `docs/requirements.md`、`docs/m1-feasibility.md`、`docs/application-analysis.md`、`docs/glossary.md` |
| 基线版本 | Windows 版 Antigravity `2.43.1`（Electron `44.9.1`） |

> **实现现状（0.9.0 预发布，2026-12-26）**：本文部分早期章节仍以「规划/M3 定稿」表述，实际已落地情况如下——① 技术形态：Node.js ESM 命令行工具 `patch/cli.mjs`（无 GUI、无第三方依赖），命令 `install/uninstall/status/diagnose`；② L1/L3（`minimal` 模式）：改写 `dist/preload.js` 追加自包含注入装载（`webFrame.executeJavaScript` 主世界脚本**以 JSON 字面量内联**，因 Electron 默认 sandbox preload 不能 `require` 相对模块），并新增 `dist/agy-i18n-core.js`、`dist/agy-i18n-translator.js`；`minimal` 不改写 `dist/main.js` 与 `app_storage.json`；③ L2（`full` 模式：主进程菜单/对话框/托盘/辅助页面）尚未实现，本文 §3.3 相关菜单模块/字面量替换属规划；④ 数据目录默认 `%LOCALAPPDATA%\antigravity-cn\`（`backup\app.asar`、`manifest.json`、`logs\patch.log`），退出码 0/1/2/10/11/12/13/14 已由 `patch/src/errors.mjs` 与 `patch/cli.mjs` 定稿；⑤ 词库位于 `locales/zh-CN/`（`renderer-extra.json`、`main.json`、`glossary.json`、`whitelist.json`），渲染层词库由构建脚本内联进注入脚本，不运行时读取外部/远程文件；⑥ 发布决策已定稿：MIT 许可、仅 GitHub 仓库/Release 分发、仅支持 Windows 10/11 x64 + 2.43.1、版本 0.9.0 预发布。详细测试证据见 `docs/testing.md` §2.1。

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
| L2 主进程中文壳层 | 翻译菜单、对话框、托盘、更新提示、辅助 HTML 页面 | `dist/main.js` 锚点调用 + 新增 `dist/agy-i18n-menu.js`；后续 `menu.js`/`tray.js`/`updater.js`/模板 | 菜单已 PoC 验证；其余 M3 |
| L3 渲染层缺口层 | 替换官方词条未覆盖的硬编码 UI 文案与属性 | 主世界 DOM 翻译层（`MutationObserver` + 词典 + 跳过规则） | M1 已验证机制；词库 M2 |
| L4 词库数据层 | 保存增量中文词库、术语与校验配置 | `locales/`（规划） | M2 |
| L5 生命周期管理层 | 检测、备份、安装、还原、重打、诊断与日志 | `patch/` 补丁工具（规划） | M3 |

```text
                        ┌──────────────────────────────┐
                        │  L5 补丁工具 CLI（M3）        │
                        │ 检测 / 备份 / 安装 / 还原 /   │
                        │ 重打 / diagnose / 日志       │
                        └──────────────┬───────────────┘
                                       │ 原子写入 + SHA-256 校验
                                       ▼
┌────────────────────────────────────────────────────────────────────┐
│ Antigravity 安装目录 %LOCALAPPDATA%\Programs\antigravity            │
│  Antigravity.exe（不改）    resources\bin\language_server.exe（不改）│
│  resources\app.asar（唯一补丁面）                                   │
│    ├─ dist/preload.js         → 追加主世界注入装载                   │
│    ├─ dist/main.js            → setupApplicationMenu 后调用重建菜单  │
│    └─ dist/agy-i18n-menu.js   → 新增主进程本地化模块（名称 M3 定稿）  │
└────────────────────────────────────────────────────────────────────┘
                                       │ 启动时执行
                                       ▼
  Electron 主进程（main.js）
    └─ setupApplicationMenu(url) → rebuildLocalizedApplicationMenu()
         └─ 读取 Menu.getApplicationMenu() → 字典翻译 label → 重建并 setApplicationMenu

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
| `app_storage.json` | 仅按约定处理必要键 | 保留用户所有既有键；不写入 `customFlagOverrides` 路径（见 §3.2） |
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

- **菜单**：在 `dist/main.js` 的 `setupApplicationMenu(url)` 调用之后，由新增模块读取当前 `Menu.getApplicationMenu()` 并递归转为模板，翻译 `label`/`sublabel` 后 `Menu.buildFromTemplate` + `Menu.setApplicationMenu` 重建。
  - 保留 `role/type/id/accelerator/icon/enabled/visible/checked/click/submenu`；
  - 必须在官方菜单构建**全部完成后**重建，以避开 `menu.js` 中 `configureEditMenu`/`configureViewZoomMenu` 按英文 label 查找的依赖；
  - Electron 返回的 role 名为小写，需大小写不敏感处理；`addWslConnectMenu` 为异步追加，需在异步完成后再翻译或统一重译。
- **对话框/托盘/更新/模板（M3）**：按词库对 `dist/main.js`、`dist/menu.js`、`dist/tray.js`、`dist/updater.js`、`dist/remote/*`、`dist/computer/*`、`dist/deviceChooser.js` 等文件中的硬编码文案做**锚点式定点替换**（改为读取词库的 `t(key)` 或由词库生成的模块）；HTML 模板（IDE 向导、遮罩、断连页等）按语言选择中文模板并设置 `<html lang="zh-CN">`。任何锚点不匹配即整体拒绝写入。

### 3.4 渲染层缺口层（L3）

- DOM 翻译层与 L1 共用主世界脚本：
  - 首轮遍历 `document.body` 文本节点与 `placeholder/title/aria-label/alt` 属性，对去空白后精确匹配词典的字符串替换并保留首尾空白；
  - `MutationObserver`（`childList/characterData/attributes`）覆盖 React 后续渲染与动态提示；
  - 跳过 `SCRIPT/STYLE/NOSCRIPT/TEXTAREA/CODE/PRE`、`contenteditable="true"`、`[data-agy-i18n-skip]`，以及聊天消息区/输入区/代码块等用户内容区域；
  - 仅处理含 ASCII 字母的文本，命中失败原样返回（O(1) 字典查找）；防重复标记 + 异常隔离。
- 带变量/插值的动态句（如 `Current parameter: X`）在 M2 以模板/正则规则扩展，默认不启用宽泛匹配，以免误译用户内容。
- 不采用拦截 `chrome.i18n.getMessage` 作为主方案：静态消息 ID 已 100% 存在于官方目录，硬编码 JSX 不经过该函数。

### 3.5 词库加载（L4）

- 规划：补充词库文件由补丁工具安装到工具目录，preload 读取/内嵌；渲染层与主进程共享同一份词库。**运行时禁止远程加载**。
- 词库文件命名、打包与加载细节在 M2/M3 确定；当前规划路径 `locales/zh-CN.override.json` 仅作占位。

## 4. 补丁生命周期与状态机（L5）

### 4.1 清单字段（M1 PoC 已验证结构）

```json
{
  "schema": "…",
  "patchVersion": "…",
  "appVersion": "2.43.1",
  "originalSha256": "…",
  "patchedSha256": "…",
  "backupSha256": "…",
  "modifiedFiles": ["dist/main.js", "dist/preload.js", "dist/agy-i18n-menu.js"],
  "patchedAt": "…"
}
```

正式实现还需记录工具版本与支持版本区间（M1 建议）；字段最终以 M3 定稿为准。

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

- **备份与清单位置**：必须放在安装目录之外（M1 建议 `%LOCALAPPDATA%\antigravity-cn\`，最终路径 M3 定稿），避免自动更新整体替换安装目录时丢失。
- **原子写入**：临时文件 → 校验 → rename 替换；任意步骤失败自动回滚，不产生半补丁状态。
- **哈希校验**：安装前校验原始文件哈希与适配表；还原前校验备份哈希；还原后校验 SHA-256 与原始一致。
- **锚点策略**：仅依赖少量稳定锚点（`dist/main.js` 的 `setupApplicationMenu(url)` 调用、`dist/preload.js` 末尾追加、新增独立模块），不做大段压缩代码逐字匹配；锚点缺失即 `incompatible`。
- **幂等**：重复安装/卸载不累加修改、不破坏备份；二次安装前先校验原备份完好。
- **日志与退出码**：日志写入工具自身目录/临时目录（不写应用日志目录、不含敏感信息）；退出码区分成功、版本不支持、文件占用、校验失败等（具体码表 M3 定稿）。

## 5. 补充词库结构（规划，M2 落地）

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

**仓库现状**：仅包含文档（`docs/`、`README.md`、`CHANGELOG.md`）与工作区配置，尚无源码目录。

**规划结构**（需求文档 §6.1，实际路径 M2/M3 定稿）：

```text
patch/        # 补丁工具源码
locales/      # 补充词库、术语表与校验配置
manifests/    # 应用版本适配清单（版本、文件哈希、注入点）
tests/        # 词条与补丁校验（含备份还原测试）
```

**技术栈现状**：M1 PoC 在 `.tmp/` 沙箱中使用 Node.js 脚本完成 asar 解包/重打包、模拟更新与还原验证；正式补丁工具采用 Node.js/TypeScript + `.cmd/.ps1` 包装，还是 PowerShell/Go 单文件，尚待拍板（需求文档 §10 第 1 条），本文件不预设结论。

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

以下事项尚未拍板（见 `docs/requirements.md` §10），实现前需由项目负责人确认，本文不擅自写死：

1. 补丁工具最终技术栈与形态：已按 Node.js ESM CLI（`patch/cli.mjs`）落地 `minimal` 模式，无 GUI；是否需要图形界面/包装脚本仍可后续确认。
2. 改写 `app.asar`：`minimal` 模式已采用（仅改 `preload.js` 并新增模块，已通过真实副本 CDP 回归）；「不改 `app.asar` 的轻量运行时模式」未采用。
3. 是否提供常驻/启动前自动检查的守护模式（P1，默认关闭或安装时可选）：待定。
4. 词库审校流程与责任人（AI 辅助初译 + 人工按术语表审校；高频英文保留策略）：待定（见 `docs/TASKS.md` T-M2-01）。
5. ~~发布与分发渠道、开源许可与支持政策~~：**已定稿（2026-12-26）**——MIT 许可；仅 GitHub 仓库/Release；仅支持 Windows 10/11 x64 + Antigravity 2.43.1；版本 0.9.0 预发布。
6. 工具数据目录、清单 schema、词库文件名与退出码码表：**已定稿**（`patch/src/paths.mjs`、`manifest.mjs`、`errors.mjs`、`locales/zh-CN/`；见上方「实现现状」）。
