# 术语表与统一口径

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/glossary.md` |
| 版本 | v1.2 |
| 日期 | 2026-12-26 |
| 状态 | 现行 |
| 关联文档 | `docs/requirements.md` 附录 B、`docs/application-analysis.md`、`docs/architecture.md` |

本表用于统一项目文档、代码、词库与界面文案中的术语。**界面译名以官方 zh-CN 词条为准**（本表译名摘自官方词条抽样与 `locales/zh-CN/glossary.json`）；新增术语先在本表登记再使用。

## 1. 产品与界面术语

| 英文 | 统一中文 | 说明 |
| --- | --- | --- |
| Antigravity | Antigravity（保留） | 产品名；必要时写作「Antigravity Hub」以区别于旧版 IDE |
| Antigravity Hub | Antigravity Hub | 本项目汉化对象（Electron + 本地 Go 语言服务器的新版桌面应用） |
| Antigravity IDE | 旧版 Antigravity IDE | VS Code 内核旧版应用，不在本项目范围 |
| Agent | 智能体 | 官方译名 |
| Subagent | 子智能体 | 官方译名 |
| Workspace | 工作区 | — |
| Task | 任务 | — |
| Project | 项目 | — |
| Command | 命令 | — |
| Conversation | 对话 | — |
| Workflow | 工作流 | — |
| Artifact | 产物 | — |
| Side Question | 支线提问 | — |
| Terminal | 终端 | — |
| Checkpoint | 检查点 | — |
| Browser | 浏览器 | — |
| Browser Use | 浏览器使用 | — |
| Computer Use | 计算机使用 | — |
| Settings | 设置 | — |
| Plugin | 插件 | — |
| Extension | 扩展 | — |
| Model | 模型 | — |
| Prompt | 提示词 | 按官方词条上下文统一 |
| Skill | Skill（保留） | 专有名词，不翻译 |
| Sidecar | Sidecar（保留） | 专有名词，不翻译 |
| Docs | 文档（菜单项按语境） | 品牌产品名可按术语表策略保留，具体以审校定稿为准 |
| Response Language | 回复语言 | 控制 AI 回复语言，与界面语言无关 |
| Display Language | 显示语言 | 界面语言 |

> 拼写与大小写约定：引言中首次出现写「Google Antigravity」（项目定位/免责声明场景），一般正文写「Antigravity」；官方 zh-CN 语言包统一写作 `zh-CN`，补充词库位于 `locales/zh-CN/`（`renderer-extra.json`、`main.json`、`glossary.json`、`whitelist.json`）。

## 2. 项目内部术语

| 术语 | 定义 |
| --- | --- |
| 官方词条 / 官方 zh-CN 语言包 | 应用内置的 `/i18n/zh-CN.json`，7,577 条，由官方维护；本项目原样复用、不篡改 |
| 缺口文案 | 官方词条未覆盖、仍以英文硬编码出现在界面的文案（渲染层约 247 条候选、主进程 UI 文件约 173 条候选 + HTML 模板整句） |
| 补充词库 | 独立于官方的增量词库，承载主进程/模板文案键与渲染层缺口覆盖项；位于 `locales/zh-CN/`（`renderer-extra.json`、`main.json`、`glossary.json`、`whitelist.json`） |
| 覆盖项 | 补充词库中用于替换或补充官方词条的条目，须记录模块/位置、英文原文、中文译文与审校状态；覆盖官方译文须写明原因 |
| 白名单 | 允许译文与英文一致的条目（品牌名、快捷键、专有名词等，如 `Skill`、`Sidecar`）及不参与 DOM 替换的区域/属性 |
| 补丁工具 | 负责检测、备份、安装、卸载还原、重打与诊断的本地命令行工具；位于 `src/`（Rust 单一二进制 `agcn`，`src/cli.rs` 为命令入口，`src/install.rs` 等为编排模块，`runtime/` 为注入脚本） |
| 补丁面 | 允许被补丁工具改写的应用文件范围；当前仅 `resources/app.asar`，明确排除 `language_server.exe` 与 `Antigravity.exe` |
| 适配清单 | 记录应用版本、文件哈希、注入锚点与支持状态的版本表；基线位于 `manifests/`，安装后运行时清单记录 `schema / toolVersion / mode / appVersion / originalSha256 / patchedSha256 / backupSha256 / backupFile / modifiedFiles / baselineId / fromVersion / configKeysChanged / patchedAt` |
| 主世界（main world） | 渲染页面自身脚本执行的 JavaScript 环境；注入脚本经 `webFrame.executeJavaScript` 在此安装 hook |
| preload / 预加载脚本 | Electron 预加载脚本 `dist/preload.js`，拥有 `webFrame` 能力，是注入装载入口 |
| 官方 i18n 框架 | 渲染层内置的 31 语言国际化框架与 `chrome.i18n` 兼容层，读取 `/i18n/<locale>.json` |
| `enable-i18n` | 官方控制 i18n 是否启用的 Mendel 实验特性键；M1 验证只需向 `GetMendelFlags` 响应帧补入该项 |
| `enable-developer-mode` | 官方开发者模式实验键；本项目**不注入、不开启**，避免暴露开发者设置 |
| `devMode` | `window.__APP_CONFIG__.devMode` 配置；本项目**不开启** |
| 最小启用 | 仅启用官方 zh-CN 的安装模式（需求 FR-09） |
| 完整汉化 | 启用官方 zh-CN + 主进程壳 + 补充词库缺口的安装模式 |
| 注入层 | 补丁写入 `preload.js` 脚本并在主世界运行的两部分逻辑：WebSocket `GetMendelFlags` hook 与 DOM 翻译层 |
| DOM 翻译层 | 通过首轮遍历 + `MutationObserver` 按词典精确替换文本节点及 `placeholder/title/aria-label/alt` 的机制，带跳过规则 |
| 跳过规则 | 不参与 DOM 翻译的区域：`SCRIPT/STYLE/NOSCRIPT/TEXTAREA/CODE/PRE`、`contenteditable="true"`、`[data-agy-i18n-skip]`，以及聊天消息区/输入框/代码块等用户内容区域（默认跳过） |
| 首屏英文闪烁 | 因等待 i18n 启用状态超时（1,500ms）先以英文启动、实验值到达后切中文的时序现象；最终稳定为中文，不视为功能失败 |

## 3. 生命周期状态（补丁工具）

| 状态/结果 | 含义 |
| --- | --- |
| 未安装（unpatched） | 安装目录为原版文件，尚无有效补丁 |
| 已安装（patched） | 补丁已写入且当前文件哈希等于清单 `patchedSha256` |
| 无需操作（already-patched） | 重复安装时检测到当前已是补丁后状态，不写入任何文件 |
| 更新后重打（repatch-after-update） | 应用自动更新替换为新版原版文件后，识别版本变化并重新备份、打补丁 |
| 不兼容（incompatible） | 版本/哈希/锚点不匹配，拒绝写入并提示用户，原文件与备份保持不变 |
| 卸载还原 | 仅当当前 `app.asar` 哈希等于清单 `patchedSha256` 时，用备份逐字节还原并经 SHA-256 校验 |
| 备份过期清理 | 应用已被更新替换（当前哈希为更新后的原版）时，卸载只清理过期清单与备份，禁止用旧备份覆盖新版文件 |

## 4. 阶段与文档术语

| 术语 | 含义 |
| --- | --- |
| M0～M5 | 项目里程碑：M0 需求基线、M1 可行性验证、M2 词库建设、M3 补丁器实现、M4 回归与发布、M5 持续维护 |
| 基线版本 | 当前设计与验证依据的 Antigravity 版本：`2.43.1`（Electron `44.9.1`） |
| PoC | 概念验证（Proof of Concept），本项目指 M1 在沙箱副本中的实测验证 |
| 沙箱 | 完整复制安装目录与隔离数据目录后用于验证的运行环境；PoC 期间真实安装目录未被改动 |
| 重打（repatch） | 应用更新后重新应用适配补丁 |
| 幂等 | 重复安装或卸载不累加修改、不破坏备份 |
| FR / NFR | 功能性需求（FR-01～FR-12）/ 非功能性需求，编号见 `docs/requirements.md` |

## 5. 关键路径与配置键

| 项 | 值 |
| --- | --- |
| 应用安装目录 | `%LOCALAPPDATA%\Programs\antigravity` |
| 主进程包 | `resources\app.asar`（入口 `dist/main.js`、菜单 `dist/menu.js`、托盘 `dist/tray.js`、更新 `dist/updater.js`、预加载 `dist/preload.js`） |
| 新增注入模块 | `dist/agy-i18n-core.js`、`dist/agy-i18n-translator.js`（`minimal`）；`dist/agy-i18n-main.js`、`dist/agy-i18n-main-menu.js`、`dist/agy-i18n-main-shell.js`（`full`） |
| 内嵌 UI 服务 | `resources\bin\language_server.exe`（`/main.js`、`/i18n/<locale>.json` 等；不修改） |
| 应用存储 | `%APPDATA%\Antigravity\app_storage.json` |
| 语言偏好键 | `agy.locale`（字符串如 `"zh-CN"`；缺省/删除 = 跟随系统） |
| 自动语言横幅键 | `agy.i18n.autoLocaleBannerDismissed` |
| 自定义 flag 覆盖键 | `jetski.developer.customFlagOverrides`（本项目**不使用**该路径） |
| 发现信息 | `%USERPROFILE%\.gemini\antigravity\daemon\hub_<port>.json`（`httpPort`、`csrfToken`、`lsVersion`） |
| 更新配置 | `resources\app-update.yml` |
| 工具数据目录 | 默认 `%LOCALAPPDATA%\antigravity-cn\`（含 `backup\app.asar`、`manifest.json`、`logs\patch.log`），位于安装目录之外 |
| 临时目录 | `.tmp/`（仓库根下，已 gitignore，不入库、任务结束清理） |
