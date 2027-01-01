# M2 补充词库与术语治理报告

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/m2-dictionary.md` |
| 版本 | v1.0 |
| 日期 | 2026-12-26 |
| 基线版本 | Windows 版 Antigravity `2.43.1`（Electron `44.9.1`，`app.asar` SHA-256 `8f9bc53c…7703d2`，未修改） |
| 数据来源 | 本机 `resources/app.asar` 解包副本（`.tmp/m2/app-src`，216 个非 `node_modules` 文件）与独立启动 `language_server.exe` 抓取的 Hub 资源（`index.html`、`main.js`、`en.json`、`zh-CN.json`）；临时目录已在收尾时清理 |
| 关联文档 | `docs/application-analysis.md`、`docs/requirements.md`、`docs/m1-feasibility.md` |

## 0. 结论摘要

| 交付项 | 结果 | 位置 |
| --- | --- | --- |
| 官方 zh-CN 词条核验 | 官方 `zh-CN.json` 与 `en.json` 均为 **7,577** 个键，**0** 缺失；不复制官方译文，运行时按消息 ID 原样复用 | 验证数据未入库，结论记录于本报告与白名单 `officialCovered` |
| 渲染层缺口清单与白名单 | 静态扫描 `ui/main.js` 4,678 处 `createElement(` 等调用，去重后 **293** 条英文候选：官方已覆盖 **44** 条（对应 89 个官方 ID）、增量翻译 **195** 条、保留英文 **14** 条、排除 **40** 条；另补充扫描外已知硬编码 **2** 条 | `locales/zh-CN/renderer-extra.json`、`locales/zh-CN/whitelist.json` |
| 主进程与模板词库 | 覆盖菜单/更新/托盘/主进程对话框/设备授权/远程断连页/SSH 提示与错误/自绘窗口按钮/IDE 向导/WSL/WebView 权限等，共 **270** 条、18 个模块 | `locales/zh-CN/main.json` |
| 术语表 | 30 个术语（与官方 zh-CN 用语核对）+ 8 条翻译约定，明确 `Skill`/`Sidecar` 等保留策略 | `locales/zh-CN/glossary.json` |
| 校验脚本 | 校验 schema、键唯一、占用/重复、占位符集合、非法控制字符、疑似未翻译、白名单交叉与候选覆盖自洽；M2 时期用 `node scripts/validate-locales.mjs` 通过（v2.0.0 起迁移为 `agcn validate`，实现见 `src/locale_validate.rs`） | `src/locale_validate.rs` |

> （2027-01-01 更新：抽样 80 条已改标 `reviewed`，其余仍 `ai-reviewed`，以 `reports/lexicon-review/` 为准。）
> 本报告生成时增量条目审校状态均为 `ai-reviewed`（AI 按术语表初译并自检）。2027-01-01 已完成 40 条抽样复核与 467 条全量复核，词条状态已全部改为 `reviewed`（复核记录见 `reports/lexicon-review/`，人工逐条抽查尚未执行）；校验脚本仍同时接受两种状态。

## 1. 基线数据与来源

### 1.1 官方词条与 Hub 资源

| 资源 | 大小 | SHA-256 | 备注 |
| --- | --- | --- | --- |
| `/i18n/zh-CN.json` | 779,693 B | `6e93924c8d7f76fe6090190c38b84b057be704261faa3fc6a1eb369c0793b226` | 7,577 键，词条结构 `{message, placeholders?}` |
| `/i18n/en.json` | 596,343 B | `1526c5bae6c99a966d43830268b3e027dc7a7fa272ea8694f429a99642326979` | 7,577 键，与中文键集合一致 |
| `/main.js` | 15,821,888 B | `ab5ba7914f0df9f9b6ebbb4e85154c623f3ede8466c0f22f22c6d2c70644e55d` | Hub 渲染包，用于渲染层候选扫描 |
| `/`（`index.html`） | 4,002 B | `205d1ff9530eb0a62f09745a2ca5a03f3decba0bb2431d8a530dae0f96aba4ae` | `window.__APP_CONFIG__` 等配置 |
| `resources/app.asar` | 8,688,903 B | `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2` | 仅沙箱解包读取，原始文件未改动 |

### 1.2 渲染层候选提取口径

- 从 `ui/main.js` 解析 `createElement(` 调用参数、JSX 等价的子节点字面量、属性表中的文案字段（`title/label/text/description/message/placeholder/tooltip/aria-label/alt/...`）以及 data 表中的 `title/label/placeholder/...` 字段。
- 过滤 Tailwind/CSS 类串、SVG 路径、压缩代码片段、`camelCase`/`CONST_CASE` 标识符、URL/路径/文件扩展名等噪声后，保留 293 条去重候选。
- 与 `en.json` 的英文 `message` 做精确匹配：命中的 44 条进入 `whitelist.officialCovered`（不写入补充词库、不复制官方译文）；其余 249 条人工分类为翻译/保留英文/排除，并在生成期断言 293 条候选全部分区且互不重叠。

### 1.3 主进程提取口径

- 解包 `app.asar` 后扫描 `dist/` 中所有原生对话框调用点（`showMessageBox`、`showErrorBox`、`showOpenDialog`、`showSaveDialog`）以及 `OpenDialog` 的 `title` 等参数；同时人工审阅菜单、托盘、通知、HTML 模板模块中的可见英文。
- 仅收入最终用户可见的标题、正文、按钮、detail 模板、HTML 可见文本与属性；日志、控制台输出、内部错误码、URL、文件路径、系统命令模板不入库（例如 `console.*`、`[AutoUpdater]`、`[SSH]` 日志与 shell 脚本片段）。
- 源字符串中的 JS 插值（`${host}`、`${label}`）统一规范为 `{host}`、`{label}` 占位符；源代码中相邻拼接的多段文案在词条中按整句归一，并在 `note` 记录“源由相邻片段拼接”。

## 2. 词库结构与字段约定

```
locales/
└─ zh-CN/
   ├─ glossary.json        术语表与翻译约定
   ├─ renderer-extra.json  渲染层增量词库（硬编码英文 → 中文）
   ├─ main.json            主进程与模板词库（模块化 key → 中文）
   └─ whitelist.json       渲染层候选分类白名单与例外项
scripts/
└─ validate-locales.mjs    词库校验脚本
```

### 2.1 通用字段

- **词库条目**（`renderer-extra.json` / `main.json`）均含：`key`、`en`、`zh`、`module`、`location`、`note`（可为空字符串）、`status`。
- `status`：`ai-reviewed`（AI 初译待复核）或 `reviewed`（已复核确认）；2027-01-01 起词库全部为 `reviewed`（见 `reports/lexicon-review/`）。
- 顶层字段：`schemaVersion: 1`、`locale: "zh-CN"`、`kind`、`baseline`、`description`、`updatedAt`。

### 2.2 `renderer-extra.json`（197 条）

- `key` 直接使用英文原文（按 `trim()` 归一化后的文本），与 `en` 相同；DOM 翻译层可直接以可见文本查表。
- 片段型文案（如 `Show all (`、`By using this app, you agree to its`、`You can change this in`）仅映射文本节点；原文尾部空格由 DOM 文本节点保留，词条键按 trim 后文本匹配。
- 源字符串中的省略号在译文中统一为 `…`（U+2026）；省略号占位符类文本（如 `Target text in PDF...`）同样在译文中使用 `…`。
- `note` 标注片段、原文尾部空格、专名保留或扫描外补充原因。

### 2.3 `main.json`（270 条、18 个模块）

- `key` 采用点分模块标识，如 `menu.file`、`menu.edit.undo`、`updater.dialog.noUpdates`、`main.dialog.quit.title`、`deviceChooser.message`、`disconnected.heading.restarting`、`ssh.prompt.title.trust`、`remote.error.authFailed.no`、`popup.security.certificate.issuedTo`、`wsl.warning.windowsFilesystem`。
- 占位符统一写作 `{name}`（如 `{host}`、`{label}`、`{count}`、`{origin}`、`{noun}`、`{requirement}`），占位符名称不得翻译；校验要求中英文占位符集合一致。
- 对话框按钮顺序、`defaultId`/`cancelId` 语义由调用方保持不变；词条只提供按钮文字。例如退出确认 `main.dialog.quit.cancel` / `main.dialog.quit.quit` 仅翻译 `Cancel` / `Quit` 文案。
- Electron 默认菜单/role 文案按 `menu.*` 统一翻译；弹窗右键编辑项复用 `popup.edit.*`（值同 `menu.edit.*`）。M3 重建菜单时需在 `setupApplicationMenu` 整体执行完后进行，避免破坏 `menu.js` 内按英文 label 查找 `File`/`Edit`/`View`/`Help` 的逻辑（M1 已验证路径）。
- HTML 模板（`wizardHtml.js`、`disconnectedPage.js`、`sshPrompts.js`、`provisionSplash.js`、`loadingOverlay.js`）仅翻译可见文本与 `title`/`aria-label`/`alt` 等属性；M3 写回模板时须同时将对应 `<html lang="en">` 改为 `zh-CN`（`loadingOverlay.js` 当前无 `<html lang>`，可按需补充）。

### 2.4 `glossary.json`

- `terms`：30 个术语，字段 `en/zh/keepEnglish/note/status`；`status` 为 `official`（对齐官方用语）、`ai-reviewed` 或 `reviewed`。
- `conventions`：8 条翻译与校验约定（保留英文清单、Google 产品名处理、省略号与空格、片段映射、中文单复数、占位符、审校状态）。

### 2.5 `whitelist.json`

- `candidateTotal: 293`、`extraRendererEntries: ["System Settings", "Privacy Settings"]`。
- `officialCovered`（44 条）：`en` + `officialIds`（89 个官方消息 ID），仅记录映射关系，不存官方译文。
- `keepEnglish`（14 条）：品牌/产品/模型/代号保留英文的原因。
- `excluded`（40 条）：非用户文案、CSS/SVG、代码片段、开发期断言、调试项、快捷键提示等及其分类与原因。
- `sameAsEnAllowed`：允许译文与英文相同的例外项（当前仅 `ssh.prompt.pin` 的 `PIN`，与官方中文词条保留 `PIN` 的用法一致）。

## 3. 覆盖统计

### 3.1 渲染层候选（293 条 → 197 条补充词条）

| 分区 | 数量 | 说明 |
| --- | ---: | --- |
| 官方已覆盖（`officialCovered`） | 44 | 例：`Provide Feedback→提供反馈`、`Code Search→代码搜索`、`New Workspace→新建工作区`、`Always Ask→总是询问`、`Zoom In→放大` 等 |
| 增量翻译（`renderer-extra.json` 候选部分） | 195 | 含 `Open in Code Search`、`Archive Workspace`、`New Side Question`、`Terms of Service`、`Input required`、`Hide/Show Error`、`Copy Trajectory ID`、`Refresh gcert Credentials`、`Platform Token`、30 个运行平台组合标签等 |
| 扫描外补充（`renderer-extra.json` 额外 2 条） | 2 | `System Settings→系统设置`、`Privacy Settings→隐私设置`（来自 `ui/main.js` 中 `Microphone blocked. Allow in …` 动态模板） |
| 保留英文（`keepEnglish`） | 14 | Google Drive/Chat/Docs/Sheets、Gemini Flash/Flash Lite/Flash Next/Pro、Nano Banana、Neon Banana、ELMO Composite、Project 4K、Best of N、VS Code |
| 排除（`excluded`） | 40 | 明细见 §3.2 |

`excluded` 分类计数：SVG 路径 8、压缩代码片段 6、CSS 类 6、CSS 值 1、内部错误/开发期断言 7、协议头名 1、代码示例 1、品牌前缀片段 1、开发调试项 6、快捷键提示 3。

### 3.2 主进程与模板词条（270 条）

| 模块 | 条数 | 主要位置 |
| --- | ---: | --- |
| `menu` | 37 | `dist/menu.js`、Electron 默认菜单/role 标签 |
| `updater` | 7 | `dist/updater.js`（MenuUpdateStep 与无更新对话框） |
| `tray` | 17 | `dist/tray.js`、`dist/main.js`、`computer/desktopTrayController.js`、`computer/computerTray.js` |
| `computer` | 2 | `computer/overlay.js`（`Agent: X` 浮层前缀、`unnamed`） |
| `main` | 13 | `dist/main.js`（退出确认、二进制缺失/启动失败、WSL 错误框、托盘项） |
| `ipc` | 5 | `dist/ipcHandlers.js`（文件夹选择/错误框） |
| `deviceChooser` | 9 | `dist/deviceChooser.js`（设备类型、授权说明、按钮） |
| `disconnected` | 14 | `dist/remote/disconnectedPage.js`（断连/重连/重启页） |
| `windowControls` | 3 | `dist/customWindowControls.js`（最小化/最大化/关闭的 title/aria-label） |
| `wizard` | 7 | `dist/ideInstall/wizardHtml.js`（欢迎页标题、正文、复选项、按钮、alt） |
| `splash` | 1 | `dist/provisionSplash.js`（`Setting up WSL: {distro}`） |
| `ssh-prompts` | 25 | `dist/remote/sshPrompts.js`（提示页、标题、按钮、SSH 窗口标题） |
| `remote` | 59 | `remoteManager.js`、`sshBridge.js`、`sshConfigHosts.js`、`sshErrorText.js`（配置文件问题、停止服务器、登录、麦克风、接管确认） |
| `remote-error` | 34 | `sshArgs.js`、`sshErrorText.js`、`sshConnection.js`（错误解释、状态进度、日志行） |
| `webview` | 5 | `dist/webviewBrowser.js`（剪贴板读取授权） |
| `webauthn` | 4 | `dist/webauthn.js`（Passkey 选择） |
| `popup-security` | 23 | `dist/webviewPopupSecurity.js`（连接信息安全摘要、证书字段、右键编辑项） |
| `wsl` | 5 | `dist/wsl.js`（WSL 路径错误/警告、下载安装状态） |

## 4. 术语与翻译决策

- 与官方 zh-CN 对齐的既有译法直接沿用：`Agent→智能体`、`Workspace→工作区`、`Coordinator→协调器`、`Side Question→支线提问`、`Sandbox→沙箱`、`Trajectory→轨迹`、`Reconnect→重新连接`、`Worktree→工作树`、`API key→API 密钥`、`Fork`/`Best of N`/`Sidecar`/`Skill` 保留英文等。
- 官方无对应或官方内部不一致时的登记决策：
  - `Orchestrator`：官方部分词条保留 `Orchestrator`、部分译作“编排器”；独立入口统一译作“编排器”，并在 glossary 备注。
  - `Chief of Staff`：官方无词条，统一译为“幕僚长”（如“幕僚长画布”“幕僚长语音模式”）。
  - `Passkey`：官方无词条，采用常见译名“通行密钥”。
  - `Extension`：需求术语表作“扩展”；组合词按官方 zh-CN 习惯译作“扩展程序”（如 `Extension (VS Code) → 扩展程序（VS Code）`），glossary 记录两者关系。
  - `PIN`：保留英文（与官方 UAC/设备等词条中保留 `PIN` 的用法一致），登记为 `sameAsEnAllowed`。
  - `Google Drive`/`Google Chat` 按官方句子保留英文；`Google Slides` 的官方词条已覆盖（`Google 幻灯片`）不在补充词库重复；`Google Docs`/`Sheets` 与 Drive/Chat 处理一致保留英文。
  - 模型与代号（Gemini 系列、Nano Banana、Neon Banana、Jetski、Cider、CitC、Cog、ABFS、Google3、Mendel、ELMO Composite、Project 4K）保留英文；`Project 4K interface without developer tooling.` 等描述句已翻译。
- 新增专有名词均已登记到 `locales/zh-CN/glossary.json`。

## 5. 校验

运行：

```bash
agcn validate   # v2.0.0 起；M2 时期为 node scripts/validate-locales.mjs
```

校验项：

1. 顶层 schema（`schemaVersion/locale/kind/baseline/description/updatedAt`）与条目必填字段；
2. `key` 非空、无首尾空白、文件内唯一；渲染层 `key === en` 且 `en` 唯一、无换行；主进程 `key` 为点分标识；
3. `en`/`zh` 非空；译文与英文相同必须命中白名单 `sameAsEnAllowed`；去占位符后含英文小写且无中文视为疑似未翻译；
4. `{name}` 占位符集合中英文一致；拒绝未转换的 `${...}` 占位符；中文省略号不得写成 `...`；
5. 拒绝非法控制字符（C0、DEL、双向控制符）；
6. 术语表：术语唯一、`keepEnglish` 语义正确、非保留术语必须含中文且不同于英文；
7. 白名单：各分类内部与跨分类无重复、不得与 `renderer-extra` 重复、`officialIds` 为数字字符串、候选覆盖数自洽（`officialCovered + 候选译文 + keepEnglish + excluded = candidateTotal`）；
8. `sameAsEnAllowed` 必须匹配实际词条。

本次实跑输出：

```
本地化词库校验通过。
  renderer-extra: 197 条（含扫描外补充 2 条）
  main: 270 条
  glossary: 30 个术语，8 条约定
  whitelist: officialCovered 44、keepEnglish 14、excluded 40，候选总数 293
```

## 6. M3 接入指引

- **渲染层**：主世界注入层读取 `locales/zh-CN/renderer-extra.json`，建立 `en(trim)→zh` 映射；文本节点按 `trim` 后文本精确匹配，命中后保留首尾空白替换中间文本；`placeholder/title/aria-label/alt` 同样按 `en` 匹配。跳过规则（`SCRIPT/STYLE/NOSCRIPT/TEXTAREA/CODE/PRE`、`contenteditable`、`[data-agy-i18n-skip]`）沿用 M1 PoC。官方词条不由本文件处理，继续由 `chrome.i18n.getMessage` 原样提供。
- **主进程**：补丁器将 `main.json` 随补丁安装到固定路径，提供 `t(key, vars)` 读取并替换 `{name}`；按 `module/location` 替换对应 `dist/*.js` 与 HTML 模板字符串。菜单在 `setupApplicationMenu`（及异步 `addWslConnectMenu`）完成后重建；对话框保持 `buttons/defaultId/cancelId` 索引与顺序，仅替换文案；含 `detail` 的路径/原始错误（如 `err.message`、`t.error`、`ssh` 原文）不得改写。
- **多段拼接文案**：`remote.signIn.detail`、`remote.signIn.finish.detail`、`remote.takeover.*` 等整句词条在源码中可能由多段字符串拼接，替换时需按整句一次写入，避免中文语序被切碎。
- **语言属性**：HTML 模板（`wizardHtml.js`、`disconnectedPage.js`、`sshPrompts.js` 及 `data:text/html` 页面）在中文模式下设置 `<html lang="zh-CN">`。
- **官方词条变更检测**：应用更新后重新抓取 `/i18n/zh-CN.json` 与 `/i18n/en.json`，对 `officialCovered` 的 `officialIds` 与英文原文做存在性校验；若某条不再由官方覆盖（键缺失或英文变化），再回落到 `renderer-extra.json` 补充或重新归类，对应 FR-08 的“官方词条升级时报告受影响覆盖项”。

## 7. 已知限制与后续验证点

- **渲染层扫描范围**：候选来自静态 `createElement`/字面量扫描，动态拼接模板（如 `Microphone blocked. Allow in ${b}.`）、服务端下发配置中的文案、第三方库内置文案可能未完全进入清单；当前 `System Settings`/`Privacy Settings` 已手工补充，M4 回归需按主要功能面抽样验证并增补。
- **片段匹配能力**：`renderer-extra.json` 中片段词条（如 `Delete`、`Show all (`、`To use the agent, please login`）依赖 DOM 文本节点拆分方式与 `trim` 后精确匹配；若运行时句子与变量在同一文本节点内拼接，M3/M4 需评估增加模板匹配或对动态句子单独处理。
- **权限引导文案**：`computer/permissionGuide.js` 在 `app.asar` 内仅发现 `Agent: {label}` 与 `unnamed`，需求中提到的 `Not in the list?` 等引导正文不在解包文件中（预计由外部辅助程序/二进制绘制），本次未纳入；M3/M4 需确认其实际来源与可汉化性。
- **guest 对话框/提示**：`guestDialogController.js`、`guestPromptController.js` 主要是页面 `alert/confirm/prompt` 桥接与文本转发，未发现主进程硬编码 UI 文案；页面侧提示卡文案属于渲染层范围，已在渲染层清单中按扫描结果覆盖。
- **审校状态**：全部词条为 AI 初译自检（`ai-reviewed`），尚未经人工终审；建议按术语表重点复核长句（SSH 错误/接管确认/隐私说明）与产品口径（Chief of Staff、Orchestrator、Extension 等）。
- **未修改真实安装目录**：M2 仅在临时目录解包与抓取，原始 `app.asar` 哈希与基线一致；`.tmp/m2` 与临时抓取数据已清理。
