# Google Antigravity 应用分析报告

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/application-analysis.md` |
| 分析对象 | Google Antigravity 桌面应用（新 Hub 版，非旧版 VS Code 内核 Antigravity IDE） |
| 版本基线 | 应用 `2.43.1`（`resources/app.asar` → `package.json`），Electron `44.9.1`（`version` 文件） |
| 分析环境 | Windows 11 IoT Enterprise LTSC 2024，系统显示语言 `zh-CN`（2052） |
| 分析日期 | 2026-12-26 |
| 分析方式 | 静态解析 `app.asar`、独立启动 `language_server.exe` 拉取内嵌 UI 资源、词条统计、二进制字符串检索 |

## 1. 应用概览

### 1.1 安装与数据目录

| 路径 | 说明 |
| --- | --- |
| `%LOCALAPPDATA%\Programs\antigravity` | 安装根目录（NSIS/electron-builder 安装，`Uninstall Antigravity.exe`） |
| `%LOCALAPPDATA%\Programs\antigravity\Antigravity.exe` | Electron 主程序（约 246.7 MB，内含 Chromium；默认菜单等 Electron 内置英文字符串硬编码于此） |
| `%LOCALAPPDATA%\Programs\antigravity\locales\*.pak` | Chromium 原生本地化包，共 55 个，含 `zh-CN.pak`、`zh-TW.pak` |
| `%LOCALAPPDATA%\Programs\antigravity\resources\app.asar` | Electron 主进程/预加载脚本包（约 8.69 MB，共 1204 文件，其中 `dist/` 212 个文件、约 4.59 MB） |
| `%LOCALAPPDATA%\Programs\antigravity\resources\bin\language_server.exe` | 核心语言服务器（约 256 MB，Go 单文件；**内嵌 Hub Web UI 全部静态资源与语言包**） |
| `%LOCALAPPDATA%\Programs\antigravity\resources\bin\agy-desktop-helper.exe` | 桌面辅助进程（约 3.36 MB） |
| `%LOCALAPPDATA%\Programs\antigravity\resources\bin\agy-desktop-rtc.exe` | WebRTC 辅助进程（约 16.1 MB） |
| `%LOCALAPPDATA%\antigravity-updater` | 自动更新缓存（`installer.exe`、`pending\Antigravity-x64.exe`） |
| `%APPDATA%\Antigravity\app_storage.json` | Hub 应用级键值存储（纯 JSON 对象，值多为字符串；`agy.locale`、自定义 flag 等均存于此） |
| `%APPDATA%\Antigravity\logs\` | `main.log`、`language_server.log` |
| `%USERPROFILE%\.gemini\antigravity\` | 应用数据目录（会话、项目、`daemon\hub_<port>.json` 等） |
| `%USERPROFILE%\.gemini\config\config.json` | 插件/侧车/用户设置（`plugins`、`sidecars`、`userSettings`） |

> 说明：`%APPDATA%\Antigravity IDE` 与 `%USERPROFILE%\.gemini\antigravity-ide` 是旧版 VS Code 内核 Antigravity IDE 的残留数据，不属于当前分析对象。

### 1.2 进程与启动链路

1. `Antigravity.exe` 启动 Electron 主进程（`app.asar` → `dist/main.js`）。
2. 主进程带参数拉起 `language_server.exe`（`dist/languageServer.js`、`dist/lsDefaults.js`）：
   - `--standalone --override_ide_name antigravity --subclient_type hub --override_ide_version 2.43.1 --http_server_port <port> --https_server_port 0 --app_data_dir antigravity --api_server_url ... --cloud_code_endpoint ... --enable_sidecars`
   - CSRF Token 经环境变量 `ANTIGRAVITY_SERVER_CSRF_TOKEN` 传入，不出现在命令行；并设 `AGY_REQUIRE_AUTHENTICATED_UI_BOOTSTRAP=1`。
3. 语言服务器监听回环随机端口，日志输出 `listening on random port at <port> for HTTP`，并写入 `%USERPROFILE%\.gemini\antigravity\daemon\hub_<port>.json`（含 `httpPort`、`csrfToken`、`lsVersion`）。
4. 主进程以管理员 CSRF 调用 `POST /auth/mint` 换取一次性 UI bootstrap token，拼成 `http://127.0.0.1:<port>/#t=<token>` 加载 Hub 窗口（`dist/authBootstrap.js`、`dist/utils.js`）。
5. Hub 窗口 WebPreferences：`nodeIntegration: false`、`contextIsolation: true`、`preload: dist/preload.js`、允许 `webviewTag`。

### 1.3 Hub Web UI 资源（内嵌于 `language_server.exe`）

实测启动独立 `language_server.exe` 后，可直接 HTTP 获取以下资源（静态资源不校验 bootstrap token）：

| 资源 | 大小（字节） | 说明 |
| --- | --- | --- |
| `/`、`/index.html` | 4,000 | 入口 HTML；注入 `window.__APP_CONFIG__ = {productName, csrfToken, appVersion, releaseChannel, devMode}`；引用下方资源；`<html lang="en">` 静态值 |
| `/main.js?v=ab5ba791` | 15,821,888 | 渲染进程主包（React 应用 + i18n 框架 + 全部 UI 逻辑与内联硬编码文案） |
| `/i18n/<locale>.json` | en 596,343；zh-CN 779,693 等 | 各语言词条目录；共 30 个真实 locale 文件，已全部实测可取 |
| `/jetbox.css?v=4374f81b` | 90,462 | 样式 |
| `/compiled_tailwind.css?v=b631f49d` | 480,591 | Tailwind 编译样式 |
| `/prism_bundle.js?v=87de4f69` | 147,225 | 代码高亮等 |

未知路径回退返回 `index.html`（SPA fallback），例如 `/main.js.map`、`/i18n/en-XA.json` 均返回 200 + HTML。

#### 1.3.1 内嵌包打包格式（为何不直接改 `language_server.exe`）

`language_server.exe` 内嵌的 UI 资源并非可被标准工具直接解包/重写的独立 ZIP：

- 文件总长约 256,059,616 字节；扫描到的 ZIP 中央目录结束记录（EOCD）位于约偏移 229,089,437，**其后仍残留约 26,970,157 字节（约 27 MB）数据**，属「二进制本体 + 内嵌资源」拼接结构。
- EOCD 解析出的中央目录条目数 579、中央目录偏移约 13,784,450、大小约 46,635；该偏移远早于内嵌 `main.js`（原始约 222 MB）的位置，条目记录与大文件偏移关系矛盾。
- 实测 .NET `ZipArchive` 以读取模式打开该 exe 报「找不到中央目录（central directory not found）」，无法直接枚举/替换内嵌条目。

结论：直接解包、替换内嵌 `main.js` / `zh-CN.json` 再重打包回 256 MB 二进制，解包重写链路不可靠，且存在完整性校验与被杀软拦截的风险；故本项目补丁面仅取 `app.asar`，不改 `language_server.exe`（与 `docs/architecture.md` §3.1 一致）。

### 1.4 自动更新

- 更新源配置：`resources/app-update.yml`（`provider: generic`，`url: https://antigravity-hub-auto-updater-974169037036.us-central1.run.app/manifest/`，缓存目录 `antigravity-updater`）。
- 启动后自动检查（`dist/updater.js`、`dist/main.js`），每 `CHECK_INTERVAL_MS` 周期检查；更新安装会整体替换安装目录（新 `app.asar` 与 `language_server.exe`）。
- 因此任何写入安装目录的补丁/注入都会被自动更新覆盖，必须设计版本检测与重打机制。

## 2. 现有国际化（i18n）机制

应用**已经内置完整的 i18n 框架与官方简体中文词条**，只是默认被特性开关关闭。

### 2.1 框架能力（位于 `/main.js`）

| 项 | 事实 |
| --- | --- |
| 支持语言（31 个） | `en en-XA fr de it zh-CN zh-TW vi ko ja pt-BR es ru id th tr hi es-419 bn pl nl fil uk ms ro sv si cs fi uz kk` |
| 词条加载 | 读取同级路径 `/i18n/<locale>.json`（从 `main.js` 的脚本 URL 推导 basePrefix）；带 `v` 版本参数；超时/重试/失败回退；缓存已加载目录 |
| API 兼容层 | 覆盖 `chrome.i18n`：`getUILanguage()` 返回当前 locale，`getMessage(id, args, opts)` 按 Chromium 扩展消息格式解析 `message` + `placeholders`；支持 `$NAME$`、`$1`、`$$` 与 `escapeLt` |
| 词条调用方式 | 业务代码统一调用 `chrome.i18n.getMessage("<19位数字ID>", [参数])`；实测 7,594 次调用，去重静态 ID 7,548 个 |
| HTML 属性 | 切换语言时更新 `document.documentElement.lang = locale` 并按需设置 `dir`（RTL 语言集合） |
| 目录 | `en.json` 7,577 键；`zh-CN.json` 7,577 键；两者键集合完全一致 |

### 2.2 语言解析与用户交互

- **解析优先级**（`b6e` 函数）：URL 查询参数 `?locale=` → 持久化偏好 `agy.locale` → `window.__APP_CONFIG__.locale` → `navigator.languages/language` → 回退 `en`。
- **自动跟随系统**：`autoSwitchMode: "post_tos"`；登录/同意 ToS 后按系统语言自动切换；若自动切换为非英文，会弹出提示横幅「Display language was automatically set to $LOCALE$ based on your system settings.」（提供撤销/关闭），关闭状态持久化于 `agy.i18n.autoLocaleBannerDismissed`。本机系统显示语言为 `zh-CN`，开启 i18n 后自动选中 `zh-CN`。
- **手动设置入口**：设置 → 外观 → 语言，组件 id `appearance-language`；下拉项为「系统默认设置 + 支持语言列表」；选择后写入 `agy.locale`（选「系统默认」时删除该键）。该组件仅在 i18n 启用时渲染（`y6e` 先判断上下文 `enabled`）。
- **持久化位置**：`%APPDATA%\Antigravity\app_storage.json`（键 `agy.locale`，值如 `"zh-CN"`；空/缺省代表跟随系统）。
- **与「回复语言」区分**：设置中另有 `Response Language`（回复语言），控制 AI 回复所用语言，与界面 i18n 无关。

### 2.3 启用条件（关键门控）

`main.js` 中特性定义：

```text
i18n: { feature: { enabled: false },
  applyFirst: [{ runtimeGating: { host: [Electron.GeminiApp] }, feature: { enabled: false } }],
  applyAll: [
    { runtimeGating: { host: [Electron, Web.Desktop.RemoteControl, Web.Mobile.RemoteControl],
                       userCohort: ["google", "external"], customFlag: "enable-i18n" }, feature: { enabled: true } },
    { runtimeGating: { customFlag: "cli-hosted-session" }, feature: { enabled: false } }
  ] }
```

启动时 `s7e()` 的判定逻辑（简化）：

1. 若 `window.__APP_CONFIG__.devMode === true`：读取自定义 flag 覆盖 `jetski.developer.customFlagOverrides["enable-i18n"]`，无覆盖时**默认 true**。
2. 否则先等待 Mendel 实验初始化；仅当实验 `enable-developer-mode` 为真时，才读取上述自定义覆盖（无覆盖时默认 true）。
3. 其余情况取 Mendel 实验 `enable-i18n` 是否为真。

相关事实：

- Mendel 实验由 `language_server` 的 `GetMendelFlags` 提供（`experimentConfig.experiments`，按 `keyString` 判定且 `disabled != true`）。独立模式未登录完整状态时返回空对象。
- 自定义 flag 覆盖存于 `app_storage.json` 键 `jetski.developer.customFlagOverrides`（JSON 字符串），由主进程同步到语言服务器（`setMendelFlagOverrides`），并影响 `mendelFlagSync`、`utils.js` 等开关判定。
- `developerMode` 特性本身也由 `customFlag: "enable-developer-mode"` 门控；渲染层存在「自定义标志（Custom Flags）」开发者设置页（`kNc`，受 `featureFlagOverrides` 开关控制）。
- 当前安装实例（2.43.1）未发现 `agy.locale` / `jetski.developer.customFlagOverrides` 配置，界面为英文；即默认门控对普通用户未开启。官方应用内已有 `https://antigravity.google/i18n` 链接（自动语言横幅中）。

**门控自举死结（代码级实证，解释为何必须走帧注入而非本地覆盖）**：

- 实验状态读取：`getExperimentEnabled(k)` 等价于 `experiments[k] ? !experiments[k].disabled : false`；`experiments` 映射只由 `GetMendelFlags` 帧的 `experimentConfig.experiments` 填充。**本地 `customFlagOverrides` 不注入该 `experiments` 映射**，因此无法靠写本地覆盖把 `enable-developer-mode` 或 `enable-i18n` 自举为真。
- `devMode` 判定：`Xj()` 读 `window.__APP_CONFIG__.devMode`，`Pra()` 读实验 `enable-developer-mode`；`__APP_CONFIG__` 由入口 HTML 预置，主进程 `app.asar` 不注入 `devMode`。本地 `Preferences`、`Local State`、`Local Storage\leveldb`、环境变量均无 i18n / devMode 开关可置真。
- 本地覆盖采信条件：`jetski.developer.customFlagOverrides` 仅在 `devMode`（`__APP_CONFIG__.devMode` 或 `enable-developer-mode` 实验为真）时才被纳入决议；非 dev 状态下被忽略。而 devMode 本身又由服务端实验/HTML 预置决定，本地无法自举。
- 进程与存储复核：本机运行进程版本确为 2.43.1（非旧版本残留）；`app_storage.json` 现存键不含 `agy.locale`、`jetski.developer.customFlagOverrides`，亦无 i18n 相关键。

### 2.4 官方 zh-CN 词条质量评估（实测）

对 `/i18n/en.json` 与 `/i18n/zh-CN.json` 做全量比对：

| 指标 | 结果 |
| --- | --- |
| 键数量 | 7,577 / 7,577，完全对齐 |
| zh-CN 缺失 / 多余 / 空值 | 0 / 0 / 0 |
| 占位符名称与引用不一致 | 0 |
| 与英文完全相同的条目 | 89（主要为品牌名、快捷键、数字/单位、`Skill`、`Enter`、`PRD` 等专有名词，合理） |
| 抽样译文质量 | 良好，术语统一（见下） |

官方术语抽样（用于本项目补充词库保持一致）：

| 英文 | 官方 zh-CN | 英文 | 官方 zh-CN |
| --- | --- | --- | --- |
| Agent | 智能体 | Subagent | 子智能体 |
| Workspace | 工作区 | Task | 任务 |
| Project | 项目 | Command | 命令 |
| Conversation | 对话 | Workflow | 工作流 |
| Artifact | 产物 | Side Question | 支线提问 |
| Terminal | 终端 | Checkpoint | 检查点 |
| Browser | 浏览器 | Browser Use | 浏览器使用 |
| Settings | 设置 | Computer Use | 计算机使用 |
| Plugin | 插件 | Skill / Sidecar | 保留英文（Skill / Sidecar） |
| Model | 模型 | Extension | 扩展 |

## 3. 未汉化缺口分析

### 3.1 Electron 主进程（`app.asar`）

主进程全部为硬编码英文，**无任何 i18n 调用**（`dist/` 中无 `chrome.i18n` / 词条加载）。主要用户可见位置：

| 文件 | 内容 | 缺口说明 |
| --- | --- | --- |
| Electron 二进制内置默认菜单 | File / Edit / View / Window / Help 及 Undo、Redo、Cut、Copy、Paste and Match Style、Delete、Select All、Reload、Force Reload、Toggle Developer Tools、Actual Size、Zoom In、Zoom Out、Full Screen 等 | 标签硬编码在 `Antigravity.exe` 字符串中（英文各 1 处），不随 `zh-CN.pak` 翻译；`menu.js` 的 `configureEditMenu` / `configureViewZoomMenu` 还依赖英文 label `'Edit'/'View'/'File'/'Help'` 查找菜单项 |
| `dist/menu.js` | 追加菜单项：`New Window`、`Docs`；macOS `Check for Updates`；Windows `Connect to WSL` / `Reopen Locally`；`Toggle Developer Tools`、`Actual Size`、`Zoom In`、`Zoom Out` | 全部硬编码英文 |
| `dist/main.js` | `Confirm Quit` / `Are you sure you want to quit?` / `There may be agents or background tasks running.`；`Binary not found`、`Startup failed`、`WSL setup failed`、`WSL distro not found` 等错误框/消息框 | `dialog.showMessageBox/showErrorBox`，硬编码英文 |
| `dist/updater.js` | `Check for Updates`、`Checking for Updates...`、`Downloading Update...`、`Restart to Update`、`No updates available`、`OK` 等 | 菜单步骤枚举 + 对话框均硬编码英文 |
| `dist/tray.js` 及 `dist/computer/*Tray*.js` | `No agents running` / `N agent(s) running`、`An agent needs your confirmation/permission`、`Stop all desktop agents`、`Review in Hub`、`Deny & Stop`、`Needs confirmation` 等 | 托盘菜单/提示硬编码英文 |
| `dist/ideInstall/wizardHtml.js` 等 | IDE 安装向导内嵌 HTML（`<html lang="en">`）：`Welcome to Antigravity`、`Setting up…`、`Welcome to the new Antigravity!`、`Download the Antigravity IDE`、`Explore the new Antigravity` 等 | HTML 模板内嵌英文，需模板级词条化 |
| `dist/provisionSplash.js`、`dist/loadingOverlay.js` | 启动/预配/加载遮罩 HTML 模板 | 含英文状态文案与 `lang` 属性 |
| `dist/remote/disconnectedPage.js`、`remoteManager.js`、`sshPrompts.js`、`hostQuestions.js` | 远程连接断连页（`Stop Server`、`Reconnecting to …`、`Disconnected from …`）、SSH 主机问答（密钥口令、密码、确认）、SSH 配置选择等（启发式候选 42 + 24 条） | 大量硬编码对话框与 HTML 页面 |
| `dist/computer/permissionGuide.js`、`overlay.js` 等 | 计算机使用权限引导、代理确认浮层（`Agent: …`、`Not in the list?` 等） | 硬编码英文，多为浏览器 `data:text/html` 页面 |
| `dist/deviceChooser.js` | `Connect a device`、`HID device`、`USB device`、`… wants to connect to a …` 等 | 设备授权弹窗 |
| `dist/guestDialogController.js`、`guestPromptController.js` | guest WebView 的 JS 对话框/提示（HTTP 认证、alert/confirm 等） | 部分为模板生成 HTML 文案 |
| `dist/wsl.js` | WSL 相关错误/提示消息（9 条候选） | 错误弹窗文案 |

按启发式扫描统计：上述主进程 UI 文件（不含 Electron 内置菜单）约有 **173 条**英文文案候选，另加上内嵌 HTML 模板（向导/遮罩/断连页/授权页）中的整句文本。

### 3.2 渲染层（`/main.js`，15.8 MB）

- 官方 i18n 覆盖 7,577 个词条、7,548 个静态消息 ID；未发现引用了但目录缺失的 ID。
- **硬编码英文残留**：按「JSX 文本 / 常见展示属性（children、label、title、description、placeholder 等）」启发式扫描，约 **247 条**英文候选（266 次出现），例如：
  - `Provide Feedback`（34 次）、`Code Search`（18 次）、`Open in Code Search`、`Archive Workspace`、`New Workspace`、`New Side Question`、`System Settings`、`Terms of Service`、`Welcome to…`、`Open in Cider`、`Copy Trajectory ID`、`Open Trajectory Debug View`、`Refresh gcert Credentials` 等。
  - 另有更宽口径（所有自然语言形态字符串字面量）约 1,640 条，包含错误提示、日志、第三方库（PDF 查看器、字体、图表）、内部调试文案等，需分类甄别后再决定是否纳入翻译。
- 静态 `index.html`：`<html lang="en">`、`<title>Antigravity</title>`（运行期由 i18n 框架更新 `lang`）。

### 3.3 其他范围外或边界项

- **Swarm 页面**：`language_server.exe` 内嵌另一套独立页面（`<!DOCTYPE html><html lang="en">`、自管 `app.js`/`styles.css`/`hive.css`，含 `Concurrency`、`workers` 等硬编码英文），不在官方词条目录中。
- **`language_server.exe` 后端输出**：日志、工具调用提示、部分错误消息为 Go 侧硬编码英文，不在 `/i18n/*.json` 目录内；模型回复语言由独立「Response Language」设置控制。
- **旧版 Antigravity IDE**（VS Code 内核）及其数据目录：不在本项目范围。
- **Electron/Chromium 原生控件**：`locales/zh-CN.pak` 已存在，文件选择框等系统原生控件是否本地化取决于 Chromium 区域设置；应用菜单与自建对话框不在此列。

## 4. 关键存储键与配置

| 位置 | 键 | 用途 | 值格式 |
| --- | --- | --- | --- |
| `%APPDATA%\Antigravity\app_storage.json` | `agy.locale` | 界面语言偏好持久化 | 字符串，如 `"zh-CN"`；删除/缺省=跟随系统 |
| 同上 | `agy.i18n.autoLocaleBannerDismissed` | 自动语言切换横幅关闭状态 | `"true"` |
| 同上 | `jetski.developer.customFlagOverrides` | 自定义 flag 覆盖 | JSON 对象字符串，如 `{"enable-i18n":true}` |
| `%USERPROFILE%\.gemini\antigravity\daemon\hub_<port>.json` | `httpPort`、`csrfToken`、`lsVersion` | 语言服务器发现信息 | 文件 |
| `resources\app-update.yml` | — | 自动更新源 | YAML |
| `%APPDATA%\Antigravity\logs\` | — | 主进程/语言服务器日志 | 文本 |

## 5. 结论

1. 官方已具备完整的界面 i18n 框架与**全量 zh-CN 语言包（7,577 条，质量良好）**，中文缺失的直接原因是 `enable-i18n` 门控未对普通用户开启，而非缺少译文。
2. 官方中文包只覆盖 Hub 渲染层词条；**Electron 主进程（菜单、对话框、托盘、向导、远程/设备/计算机使用提示、遮罩页）与渲染层少量硬编码文案仍为英文**，需增量自译补齐。
3. 控制语言/开关的数据文件是 `app_storage.json`；应用安装文件可定位为 `app.asar`（主进程补丁面）与 `language_server.exe`（内嵌渲染资源，建议尽量不直接改动）。
4. 应用自动更新会整体替换安装目录，任何补丁工具都必须具备版本识别、原始文件备份、一键还原与更新后重打能力。
5. 本机系统语言已是 `zh-CN`，一旦启用 i18n，框架会按系统语言自动选中 `zh-CN`（post_tos 自动切换并提供横幅提示）。
