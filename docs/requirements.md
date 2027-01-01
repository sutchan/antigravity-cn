# Google Antigravity 简体中文汉化需求文档

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/requirements.md` |
| 版本 | v2.5（需求基线 + 发布决策、full 模式与 Rust 重构 2.0.0；2.0.3 T-LOC-06、2.0.4 审查修复、2.0.5 进程检测健壮性与官方语料核对口径同步） |
| 日期 | 2026-12-29 |
| 状态 | 需求已定稿；M1～M4 核心已完成（`minimal` 与 `full` 模式均已落地并通过真实应用隔离回归与 asar 副本验证）；未逐项验证的手工边界列入 T-M4-01 |
| 关联文档 | `docs/application-analysis.md`（应用分析报告，含证据与实测数据）；`docs/m1-feasibility.md`（M1 PoC 记录与最终技术选型）；`docs/m2-dictionary.md`（M2 词库建设报告与校验结果） |
| 基线版本 | Windows 版 Antigravity `2.43.1`（Electron `44.9.1`） |

## 0. 已确认决策

| 决策项 | 结论 | 含义与影响 |
| --- | --- | --- |
| 交付形态 | **补丁工具 + 中文词库** | 交付可逆的补丁安装/卸载工具及补充词库；自动备份并改写 `app.asar` 等安装文件，解锁官方 zh-CN 并补齐缺口；需随版本适配维护 |
| 汉化范围 | **Hub 界面 + 主进程壳** | 覆盖 Hub Web 界面（官方 zh-CN 词条 + 未国际化硬编码文案）与 Electron 主进程原生菜单、弹窗、托盘、向导、辅助页面 |
| 平台与版本 | **Windows 优先 + 更新兼容** | 以 Windows 版 2.43.x 设计与验证；补丁工具需识别自动更新后的版本变化并支持重打 |
| 词库策略 | **官方词条为主 + 增量自译** | 复用官方 zh-CN 7,577 条词条；仅对未汉化部分增量翻译并统一术语表与审校 |
| 许可与分发（2026-12-26） | **MIT + 仅 GitHub 仓库/Release** | 代码与自译补充词库采用 MIT 许可；仅经 GitHub 仓库/Release 分发（不含官方文件与官方词条），不发布 npm 公共包 |
| 支持政策（2026-12-26） | **仅 Windows 10/11 x64 + Antigravity 2.43.1** | 其他版本由工具返回 `incompatible` 并零写入拒绝，适配后另行发布 |
| 版本编号（2027-01-01） | **2.0.5** | `VERSION` 与 `Cargo.toml` 为 2.0.5（`Cargo.lock` 同步）；2.0.0 为 Rust 重构版，2.0.1 为审查修复、模块拆分与文档同步版，2.0.2 为沙箱复验证据回填与发布产物重建版，2.0.3 为 T-LOC-06 官方词条键变化检测版，2.0.4 为全量代码审查修复版；版本历史见 `CHANGELOG.md`（`0.9.0` 为预发布基线） |
| 工具形态（2026-12-28） | **仅 CLI，不提供 GUI/包装脚本** | 维持 `agcn` 命令行（单一 Rust 二进制，`cargo` 构建/测试），不提供图形界面或 `.cmd`/`.ps1` 双击包装，降低维护面 |
| 守护模式（2026-12-28） | **不提供** | 不设常驻守护/自动重打；应用更新后由用户手动运行 `install`（已有 `repatch-after-update` 检测与提示） |
| 词库人工终审（2026-12-28） | **抽查确认后统一改标 `reviewed`** | 接受 AI 辅助初译；由用户按 `agcn review-lexicon` 对照表抽查并确认，再将词条状态统一由 `ai-reviewed` 改标 `reviewed` |

## 1. 背景与目标

### 1.1 背景

Google Antigravity（2.43.1）为 Electron + 本地 Go 语言服务器架构的桌面应用。经分析（见 `docs/application-analysis.md`）：

- 应用已内置完整 i18n 框架与**官方简体中文语言包**（`/i18n/zh-CN.json`，7,577 条，键覆盖与占位符一致性均无缺陷），但被 `enable-i18n` 特性开关默认关闭，普通用户界面仍为英文。
- 即使解锁官方中文包，Electron 主进程的全部原生菜单、系统对话框、托盘、安装向导、远程/设备/计算机使用提示等仍为硬编码英文；渲染层另存在约 247 条 JSX 级硬编码英文及错误/动态文案不在官方词条内。
- Electron 默认应用菜单标签硬编码在 `Antigravity.exe` 中，不随系统中文区域包自动翻译。
- 应用自带自动更新，会整体替换安装目录，任何本地汉化方案都需具备可逆性与更新后恢复能力。

### 1.2 目标

1. 在 Windows 上为 Antigravity 提供**完整、稳定、可逆、可随版本重打**的简体中文界面，覆盖 Hub 渲染界面与 Electron 主进程壳。
2. 最大化复用官方 zh-CN 词条（零篡改、不降低官方译文质量），仅对缺口做增量翻译，并保持术语与官方一致。
3. 提供一键安装/卸载/还原、版本检测与更新后重打能力；不破坏应用登录、会话、网络请求与自动更新功能。

### 1.3 非目标

- 不汉化 AI 模型回复内容（由应用内「回复语言」设置控制，属于产品功能而非界面汉化）。
- 不汉化后端日志、调试输出、工具调用原始输出等非最终用户界面内容。
- 不包含旧版 Antigravity IDE（VS Code 内核）、实验性 Swarm 独立页面（列为 P2 可选）。
- 不修改或绕过账号登录、鉴权、网络传输与遥测逻辑；不提供任何破解/去限制功能。

## 2. 用户与使用场景

| 角色 | 场景 | 期望 |
| --- | --- | --- |
| 中文个人用户 | 首次安装 Antigravity（英文界面），运行汉化工具后启动 | 主界面、菜单、弹窗、托盘一次性切为简体中文；可随时还原 |
| 已使用用户 | 升级到新版 Antigravity 后补丁被覆盖 | 工具能检测版本变化并提示/执行重打，不需重新学习操作 |
| 希望保留英文的用户 | 临时切换或卸载汉化 | 支持切回英文/还原原始文件；不影响官方自动更新 |
| 维护者 | 官方词库更新、硬编码文案变动 | 有规范的词库文件、术语表与校验脚本，便于增量维护 |

## 3. 需求范围与边界

**范围内**：

- 官方 zh-CN 语言包启用与语言选择（自动跟随系统 zh-CN / 手动切换 / 持久化 / 切回英文）。
- Hub 渲染层官方词条未覆盖的硬编码英文文案（可见 UI，含设置、错误提示、对话框、空状态等）。
- Electron 主进程：应用菜单（含默认 Electron 菜单与追加项）、退出确认、更新提示/菜单、启动错误对话框、WSL 相关项、托盘菜单、IDE 安装向导页、预配/加载遮罩页、远程连接断连页与 SSH 提示、设备连接弹窗、guest 对话框、计算机使用权限引导与浮层。
- 补丁工具：安装检测、版本识别、备份、安装、卸载/还原、更新兼容重打、日志与校验。
- 补充词库与术语表、审校与校验流程。

**范围外（后续可扩展）**：

- Swarm 实验页面、`language_server.exe` 后端输出、旧版 Antigravity IDE、macOS/Linux 适配（预留架构，不在本期验收）。

## 4. 功能需求

> 优先级：P0 = 本期必须；P1 = 本期应做（不影响主路径可降级）；P2 = 可选/后续。
> 需求编号供设计、开发与测试追溯。

### FR-01 官方中文语言包启用（P0）

- 补丁安装后，Antigravity Hub 界面应启用官方 i18n（`enable-i18n` 生效），并在系统显示语言为中文时自动处于 `zh-CN`。
- 必须保证官方 `/i18n/zh-CN.json` 的 7,577 条词条被原样复用，不改写官方译文内容；如需修正，只能在补充词库层以独立覆盖项实现并记录原因。
- 语言解析顺序保持官方实现：`?locale=` → 持久化 `agy.locale` → 应用配置 locale → 系统语言 → `en`；不得绕过或破坏官方回退逻辑。
- 补丁不得导致语言目录请求失败时白屏或崩溃（官方会回退 `en`，需保持该行为）。

### FR-02 语言偏好与切换（P0）

- 默认策略：中文系统自动使用 `zh-CN`；非中文系统保持官方默认（英文），用户可在设置中手动选择。
- 设置 → 外观 → 语言（`appearance-language`）应可见且可用；提供「系统默认 + 语言列表」，选择后持久化 `agy.locale` 并即时生效。
- 提供切回英文（或「系统默认」）与完全卸载汉化的路径。
- 若自动切换横幅出现，其文案与按钮应正常中文显示，关闭/撤销行为正常。
- 应用更新后若 `agy.locale` 保留，应继续生效；若用户曾显式选择「系统默认」，不得强行覆盖为 `zh-CN`。

### FR-03 Hub 渲染层缺口文案汉化（P0）

- 对官方词条未覆盖的可见硬编码英文进行汉化，范围为最终用户可见界面文案（含按钮、标题、占位符、空状态、提示、确认框、错误消息、无障碍标签等）。
- 不纳入：调试/内部标识、第三方库内置文案（除非直接暴露给用户且影响主流程）、日志、URL、代码片段、品牌产品名与专有名词（按术语表白名单保留）。
- 文案替换必须保证占位符、变量、HTML 标签、快捷键文本与原文语义一致；不得破坏 `escapeLt` 等特殊转义要求。
- 实现方式应尽量避免直接改写 15.8 MB 主包文本（可评估在渲染层加载期注入补充词典/覆盖层，具体见第 6 节），需保证升级后可通过版本适配快速恢复。
- 已知重点样例（详见分析报告）：`Provide Feedback`、`Code Search`、`Open in Code Search`、`Archive Workspace`、`New Workspace`、`New Side Question`、`System Settings`、`Terms of Service`、`Open in Cider`、`Copy Trajectory ID`、`Open Trajectory Debug View`、`Refresh gcert Credentials`、`Input required`、`Not connected` 等。

### FR-04 原生应用菜单汉化（P0）

- 主窗口应用菜单（File / Edit / View / Window / Help 及各项）整体显示简体中文，覆盖 Electron 默认菜单项与本应用追加项：
  - 默认项：New/Open/Close、Undo/Redo/Cut/Copy/Paste/Paste and Match Style/Delete/Select All、Reload/Force Reload/Toggle Developer Tools、Actual Size/Zoom In/Zoom Out/Full Screen、Minimize/Close/Quit 等平台实际可见项。
  - 追加项：`New Window`、`Docs`、`Connect to WSL`、`Reopen Locally`、`Check for Updates`（macOS/Windows 实际可见项）。
- 菜单项加速键、role 行为、可见性、enabled 状态与原版一致；不得因翻译破坏 `menu.js` 中按英文 label 查找菜单的逻辑（`File`/`Edit`/`View`/`Help`），需同步调整或采用等价构建方式。
- 菜单栏中不得出现中英混杂（除品牌名 `Antigravity`、产品名 `Docs` 可按术语表处理）。

### FR-05 主进程系统对话框与提示汉化（P0）

- 覆盖以下用户可见 `dialog.showMessageBox/showErrorBox` 与提示文案（按实际触发路径验收）：
  - 退出确认：`Confirm Quit` / `Are you sure you want to quit?` / `There may be agents or background tasks running.` / `Cancel` / `Quit`。
  - 更新相关：`Check for Updates`、`Checking for Updates...`、`Downloading Update...`、`Restart to Update`、`No updates available`、`OK` 及更新失败提示。
  - 启动错误：`Binary not found`、`Startup failed`、`WSL setup failed` 及详情文本。
  - WSL：`WSL distro not found`、`Connect to WSL`、`Reopen Locally` 等。
- 对话框标题、正文、按钮、`detail` 均需翻译；按钮顺序、默认按钮与取消语义保持不变；`detail` 中的路径/错误原文不得被改写。

### FR-06 托盘与后台提示汉化（P1）

- 托盘菜单及提示：`No agents running` / `N agent(s) running`（中文注意单复数不适用，统一如「N 个智能体运行中」）、`An agent needs your confirmation`、`An agent needs your permission`、`Stop all desktop agents`、`Review in Hub`、`Deny & Stop`、`Needs confirmation` 等。
- 托盘工具提示中的产品名与窗口/代理数量格式保持可读（如 `Antigravity（2 个智能体运行中）`，具体格式见设计阶段）。
- 托盘菜单的勾选/禁用状态与点击行为不变。

### FR-07 辅助页面与向导模板汉化（P0/P1）

| 页面 | 位置 | 优先级 | 要求 |
| --- | --- | --- | --- |
| IDE 安装向导 | `ideInstall/wizardHtml.js` | P0 | 标题、正文、按钮、状态文本全部中文；`<html lang>` 改为 `zh-CN`；保留原有布局与 `-webkit-app-region` 拖拽等行为 |
| 启动预配/加载遮罩 | `provisionSplash.js`、`loadingOverlay.js` | P1 | 可见文案中文；不阻塞加载流程 |
| 远程断连页 | `remote/disconnectedPage.js` | P0 | `Stop Server`、`Restarting…`、`Reconnecting…`、`Disconnected from…` 等中文；服务器名/主机名占位保留 |
| SSH/远程主机问答 | `remote/remoteManager.js`、`sshPrompts.js`、`hostQuestions.js` | P0 | 标题、提示、标签（密码/密钥口令/确认）、按钮、错误消息中文；不得改变输入字段类型与提交逻辑 |
| 设备连接授权 | `deviceChooser.js` | P0 | 标题「连接设备」、设备类型名、授权说明、按钮中文；设备名/来源原样保留 |
| guest 对话框与提示 | `guestDialogController.js`、`guestPromptController.js` | P1 | 嵌入页触发的提示/确认/认证对话框中文；错误与字段值原样保留 |
| 计算机使用权限引导/浮层 | `computer/permissionGuide.js`、`overlay.js` 等 | P1 | 权限步骤说明、`Agent: X`、`Not in the list?` 等中文；不改变权限申请流程 |
| WSL 提示 | `wsl.js` | P1 | 错误与提示消息中文 |

### FR-08 补充词库与术语治理（P0）

- 词库文件采用**独立于官方的增量词库**，至少包含两类条目：
  1. **渲染层覆盖/补充**：以稳定标识（官方消息 ID 或英文原文键）映射中文译文；
  2. **主进程与模板文案**：按模块/键组织（如 `menu.newWindow`、`dialog.quit.title`），支持占位符（如 `{name}`、`{count}`）与复数/数量处理说明。
- 词库必须包含：键、英文原文、中文译文、模块/位置、备注（可选）、审校状态。
- 术语必须与官方 zh-CN 词条保持一致（见附录 B）；新增专有名词需登记术语表。
- 提供词条校验脚本或在补丁构建流程中校验：
  - 键唯一且非空；
  - 译文非空、与英文必须不同（白名单除外）；
  - 占位符/变量集合与英文一致；
  - 不引入非法控制字符、明显未翻译片段（如整句仍为英文）。
- 官方词条升级时（应用更新），工具需能检测 `zh-CN.json` 键变化并报告受影响的自定义覆盖项。

### FR-09 补丁工具：安装、卸载与还原（P0）

工具形态：命令行优先（可附 `.bat`/`.ps1` 一键包装；可选图形界面不作为本期必需）。

- **环境检测**：
  - 自动定位安装目录（默认 `%LOCALAPPDATA%\Programs\antigravity`，支持自定义路径/参数指定）；
  - 校验目标文件存在与版本（读取 `app.asar` 内 `package.json` version / `resources.version` / 可执行文件信息）；
  - 检测 Antigravity 相关进程是否在运行；运行中必须提示并中止写入（避免文件占用/损坏），不得强杀用户进程。
  - 进程检测按镜像名逐个过滤查询（不全量枚举进程表），且检测命令必须在有限时间内返回（实现取 15 秒）；超时视为「无法确认应用空闲」，按同一原则中止写入、不修改任何文件，并以明确退出码（`13`）与中文原因返回。
- **备份**：
  - 安装前对将被修改的每一个原始文件生成备份并记录 SHA-256、版本号、补丁器版本、时间；
  - 备份目录与恢复清单（manifest）存放位置固定、可审计、不入用户会话数据。
- **安装**：
  - 支持「官方中文启用」最小集与「完整汉化（含主进程与补充词库）」；
  - 写入采用原子替换（临时文件 + 校验 + rename），失败时自动回滚；
  - 完成后提示用户重启 Antigravity 生效。
- **状态查询**：显示当前是否已打补丁、补丁版本、对应应用版本、可还原状态。
- **卸载/还原**：
  - 校验备份哈希后将安装目录恢复为原始文件（逐字节一致）；
  - 还原 `app_storage.json` 中由补丁工具引入的键（如 `jetski.developer.customFlagOverrides` 中仅由本工具添加的项、必要的 `agy.locale` 处理策略），不得误删用户原有设置；
  - 支持用户数据保留策略（汉化不触碰会话/项目/登录态）。
- **幂等**：重复安装/卸载不累加修改、不破坏备份；二次安装覆盖升级补丁时先校验原备份完好。
- **日志与退出码**：记录操作日志（不含敏感信息），以明确退出码区分成功/版本不支持/文件占用/校验失败等。

### FR-10 自动更新兼容（P0）

- 工具需能识别应用版本与安装文件哈希变化（自动更新后会替换 `app.asar`、`language_server.exe` 等）。
- 提供「检测并重打」能力：应用更新后运行工具可重新适配并重打，无需用户手工重装；
- 对未知/不兼容的新版本：拒绝盲目打补丁并明确提示（不匹配基线），保留原文件与备份；可提示用户提交适配请求；
- 可选增强（P1）：提供后台/托盘守护或启动前自动检查（默认关闭，需用户显式启用），在检测到版本变化时提示一键重打；
- 工具不得禁用或破坏官方自动更新机制；不得因更新后补丁残留导致应用启动失败（如渲染层注入应做失败兜底）。

### FR-11 诊断与日志（P1）

- 提供 `doctor` 类诊断命令/输出：安装路径、应用版本、补丁状态、备份完整性、官方 zh-CN 词条可用性、语言配置键值（脱敏）、最近的错误摘要。
- 日志文件位于工具自身目录/临时目录，不写入应用日志目录，不包含账号、Cookie、Token 等敏感信息。

### FR-12 渲染层缺口文案的注入策略（P0，方案约束）

- 补丁对渲染层缺口的处理必须满足以下约束之一（最终方案见第 6 节设计）：
  - 加载期注入补充词典/翻译函数（preload/主世界脚本），不改动或尽量少改动 15.8 MB 的 `main.js` 原文；
  - 若必须修改嵌入资源，须避免直接改动 `language_server.exe` 二进制（优先通过 Electron 层拦截/注入实现），以降低更新脆弱性与杀软风险。
- 注入脚本必须：
  - 在应用自有脚本执行前完成关键开关/配置生效；
  - 异常时静默降级为原版英文界面，不阻塞应用启动；
  - 不收集或外传任何数据，不发起外部网络请求；
  - 不改变 React 事件处理、路由与状态管理行为。

## 5. 非功能需求（NFR）

| 类别 | 要求 |
| --- | --- |
| 兼容性 | Windows 10/11 x64；基线 Antigravity 2.43.1；对 2.43.x 后续小版本尽量向前兼容，未知版本安全拒绝 |
| 性能 | 补丁安装/卸载在普通 SSD 上 ≤ 30 秒；相对原版，启动时间增量 ≤ 1 秒，常驻内存增量可忽略；不显著增大安装体积（备份除外） |
| 安全与合规 | 不绕过授权/登录；不修改网络请求、Cookie、Token；不注入远程脚本；仅本地替换展示层文案；不触碰用户会话与项目数据；备份与还原哈希校验；工具日志脱敏 |
| 合规提示 | 官方 zh-CN 词条再分发与修改需遵守 Google 相关条款；本项目定位为个人/社区本地化工具，文档与发布页需声明与 Google 无关、不提供破解功能；若官方条款不允许再分发官方译文，则工具默认在用户本机读取官方词条，补充词库以自译为主 |
| 可逆性 | 卸载后安装目录文件与安装前逐字节一致（SHA-256 对齐）；对 `app_storage.json` 的改动可精确回滚且不误删用户原有键 |
| 可维护性 | 词库与代码分离；词库可审校、可校验、可增量合并；补丁器对应用版本/哈希有 manifest 适配表 |
| 可访问性 | 中文界面下 `document.documentElement.lang` 为 `zh-CN`；中文字体使用系统字体回退（Microsoft YaHei / PingFang 等）；中文文案不依赖过窄固定宽度导致截断，必要时调整样式 |
| 可靠性 | 任意步骤失败自动回滚；中途断电/文件被占用不产生半补丁状态（临时文件 + 原子替换 + 启动自检）；提供急停/还原命令 |
| 可测试性 | 提供自动化校验脚本（词条完整性、占位符、备份还原哈希、覆盖清单）与手工验收清单 |

## 6. 技术方案（初版）

### 6.1 总体组成

```
antigravity-cn/
├─ docs/                      需求与分析文档
├─ src/                       补丁工具与工具子命令源码（Rust，单一二进制 agcn；依赖 serde/serde_json/sha2/regex/flate2）
├─ runtime/                   注入到应用的运行时脚本（编译期内嵌）
├─ locales/                   补充词库（zh-CN）与术语表/校验配置（编译期内嵌）
├─ manifests/                 应用版本适配基线（版本、文件哈希、注入锚点，编译期内嵌）
├─ tests/                     Rust 集成测试（词条校验、运行时契约、补丁生命周期、回滚与加固等）
└─ landing/ + vercel.json     Vercel 静态落地页与部署配置
```

> 上述目录已按 2.0.5 现状落地；`full` 模式主进程壳层模块（`agy-i18n-main.js`/`main-menu.js`/`main-shell.js` 与 `src/main_literals.rs`）已接入编排；词库校验、版本一致性、边界审计、词库审校、补丁构建与官方词条键变化检测均已由 `agcn` 子命令（`validate`/`check-version`/`audit-boundaries`/`review-lexicon`/`build-patch`/`check-official`）实现。

### 6.2 关键技术点与备选路径

| 目标 | 推荐路径 | 备选/说明 |
| --- | --- | --- |
| 启用官方 zh-CN | 通过补丁注入使 `enable-i18n` 生效。**M1 已验证路径**：`dist/preload.js` 经 `webFrame.executeJavaScript` 在主世界包装 `WebSocket`，仅向本地 `GetMendelFlags` 响应的 `data` 帧补入 `enable-i18n` 实验项；不开启 `devMode`、不注入 `enable-developer-mode`（详见 `docs/m1-feasibility.md` §1） | 仅写 `app_storage.json` 的 `customFlagOverrides` + `agy.locale`（零改动）：需 `enable-developer-mode` 实验生效，否则无效，且开启后会暴露开发者设置；直接写 `localStorage['agy.locale']` 经实测无效 |
| 渲染层缺口 | 主世界 DOM 翻译层（`MutationObserver` + 词典 + 跳过规则），由 `dist/preload.js` 内联脚本在加载期注入 | 不推荐直接替换 `language_server.exe` 内嵌的 `main.js`/`zh-CN.json`（256 MB 二进制、更新频繁、无签名校验保障） |
| 主进程菜单 | 在 `dist/main.js` 锚点注入 `dist/agy-i18n-main.js`，运行时包装 `Menu`/`Tray`/`dialog` 等 API 翻译并重建菜单 | Electron 默认菜单模板位于 `Antigravity.exe` 内不可改；需在 main 进程创建后替换整个 ApplicationMenu（或基于默认模板重建中文菜单） |
| 主进程对话框/托盘/模板 | 运行时包装 `dialog`/`Tray`/`BrowserWindow` 等 API 翻译；`data:text/html` 辅助页面由词库翻译；通知标题与托盘状态由 `src/main_literals.rs` 定点替换 | 也可直接替换 `dist/` 源码字符串，但需逐版本维护锚点，成本更高 |
| 词库加载 | 词库位于 `locales/zh-CN/`：渲染层 DOM 注入层使用 `renderer-extra.json`（197 条，`key === en`）；主进程原生文案使用 `main.json`（270 条点分 key）；`glossary.json`（30 术语与约定）供审校/回归对照；`whitelist.json` 记录官方已覆盖、保留英文与排除项（`src/locale_validate.rs` / `agcn validate` 校验） | 词库由构建脚本在构建期内联进注入脚本，不运行时读取外部文件；官方 7,577 条词条不随工具分发，运行时读取用户本机原有 `/i18n/zh-CN.json` |
| 更新兼容 | 补丁器维护 `manifests/`（应用版本 → 支持状态与文件哈希）；安装时记录原始文件备份、SHA-256 与工具版本；更新后检测哈希不匹配并提示重打 | 可选 P1：启动前守护检查 |

### 6.3 方案对比摘要

| 方案 | 覆盖完整度 | 风险/成本 | 结论 |
| --- | --- | --- | --- |
| A. 补丁工具 + 中文词库（改写 `app.asar` + 加载期注入 + 补充词库） | 高（官方中文 + 主进程壳 + 缺口文案） | 中（需版本适配、杀软/UAC 提示） | **采用** |
| B. 零改动配置脚本（仅写 `app_storage.json`） | 低（依赖实验开关；主进程全英文） | 极低 | 作为降级子集备选 |
| C. 纯运行时外挂（不改安装文件，DOM 运行时翻译为主） | 中低（主进程菜单/弹窗无法覆盖或需注入技巧） | 中高（脆性大） | 不单独采用，可复用其注入思路 |
| D. 重打包完整汉化发行版 | 最高（含 Swarm/后端） | 高（版权、更新、分发、安全风险） | 不采用 |

### 6.4 M1 可行性验证结论（已实测，详见 `docs/m1-feasibility.md`）

- **官方 zh-CN 启用**：`dist/preload.js` 追加 `webFrame.executeJavaScript` 主世界 hook，包装 `WebSocket` 并在 `GetMendelFlags` 响应的 `data` 帧补入 `{keyString:"enable-i18n", disabled:false}`；仅注入 `enable-i18n`（不注入 `enable-developer-mode`、不开启 `devMode`），实测 `html lang=zh-CN`、`chrome.i18n.getMessage` 与设置页均为中文。
- **主进程中文菜单**：新增模块在 `setupApplicationMenu(url)` 之后读取 `Menu.getApplicationMenu()`，按字典翻译后 `Menu.buildFromTemplate` 重建并以 `Menu.setApplicationMenu` 应用；实测 `File/Edit/View/Window` 及子项全部中文。
- **更新重打**：按「版本 + 原始/补丁后 SHA-256 + 清单」校验；已验证安装、幂等、模拟 2.43.1→2.43.2 更新重打、不兼容版本安全拒绝（零写入）、卸载逐字节还原。正式实现须将备份/清单移出安装目录，并为卸载增加「当前哈希等于补丁后哈希才还原」保护。
- **缺口词库**：主世界 DOM 翻译层（`MutationObserver` + 字典 + 跳过规则）已验证可替换硬编码文案与占位符/标题属性；正式词库已在 M2 生成于 `locales/zh-CN/`（渲染层 197 条、主进程 270 条、术语表 30 条、白名单 293 候选分类），词条已于 2027-01-01 全部改标 `reviewed`（40 条抽样复核 + 467 条全量复核，记录见 `reports/lexicon-review/`；人工逐条抽查尚未执行），校验实现 `src/locale_validate.rs`（`agcn validate`）通过（详见 `docs/m2-dictionary.md`）。

## 7. 验收标准

### 7.1 功能验收清单（摘要）

1. **官方语言包**：安装补丁后启动，在 zh-CN 系统上 Hub 主界面、侧边栏、命令面板、设置页均显示简体中文；设置 → 外观 → 语言显示为「简体中文」且可切换为英文/系统默认；`agy.locale` 按预期写入。
2. **主菜单**：应用菜单全部为中文（无英文残留），所有菜单项可点击且行为与原版一致；`File/Edit/View/Window/Help` 对应中文菜单下的子项（新建窗口、缩放、重载、开发者工具、粘贴并匹配样式等）功能正常。
3. **对话框**：触发退出确认、检查更新（无更新提示）、启动错误、WSL 提示、SSH 问答、设备连接等，标题/正文/按钮/详情均为中文；按钮语义与默认行为与原版一致。
4. **辅助页面**：IDE 安装向导、断连页、计算机使用引导页、预配/加载遮罩在可触发条件下显示中文且 `lang="zh-CN"`。
5. **托盘**：若启用后台/托盘场景，菜单项与提示为中文且状态正确。
6. **缺口文案**：抽查 FR-03 样例清单中文显示；切换英文时完整恢复英文；无乱码、无未替换占位符、无 `undefined`/`[object Object]` 等异常。
7. **安装/还原**：全新安装可卸载还原；`app.asar` 等恢复后与备份 SHA-256 一致；`app_storage.json` 原有键未被删除/篡改（除补丁约定的新增键）；重复安装/卸载幂等。
8. **更新兼容**：模拟更新（替换为新版原版文件）后运行工具，能识别版本/哈希变化并重打成功；不支持版本安全拒绝并给出清晰提示。
9. **异常安全**：应用运行中安装时明确中止且无文件损坏；注入脚本失效时应用仍能以英文正常启动。

### 7.2 质量指标

| 指标 | 目标 |
| --- | --- |
| 官方 zh-CN 词条完整率 | 100%（7,577/7,577 键均有译文，0 缺失、0 占位符错误；其中 89 条与英文相同，属品牌/快捷键/专有名词等合理保留） |
| 范围可见文案汉化覆盖率 | 主进程 UI 文件与清单内渲染层可见文案 100%（按验收清单抽样复核；白名单项除外） |
| 占位符/变量一致性校验 | 100% 通过 |
| 备份还原校验 | SHA-256 100% 一致 |
| 崩溃/白屏回归 | 0 起；核心流程（登录、发消息、终端、文件操作、设置、更新检查）全部通过 |
| 启动性能增量 | ≤ 1 秒 |

### 7.3 测试矩阵

- 系统语言：`zh-CN`（自动中文）、`en-US`（默认英文，可手动切中文）。
- 应用状态：首次启动/已登录、已有旧 `app_storage.json`、应用运行中/未运行、应用自动更新前后。
- 模式：最小启用（仅官方中文）与完整汉化（含主进程壳与补充词库）。
- 安装路径：默认路径与自定义路径（若支持）。

## 8. 里程碑

| 阶段 | 内容 | 交付物 |
| --- | --- | --- |
| M0 需求基线 | 应用分析与需求确认（本轮） | `docs/application-analysis.md`、`docs/requirements.md` |
| M1 可行性验证（PoC） | 验证：① 启用官方 zh-CN 的最优注入路径；② `app.asar` 主进程中文菜单重建方案；③ 更新后重打流程；④ 注入层词库增强可行性（已完成） | PoC 记录与最终技术选型：`docs/m1-feasibility.md` |
| M2 词库建设（已完成） | 提取并校验官方词条、整理渲染层缺口清单与白名单、主进程/模板词条提取、增量翻译与审校、术语表定稿 | `locales/zh-CN/`（`renderer-extra.json` 197 条、`main.json` 270 条、`glossary.json` 30 术语、`whitelist.json` 293 候选分类）、校验模块 `src/locale_validate.rs`、`docs/m2-dictionary.md`；2027-01-01 全部词条改标 `reviewed`（复核记录见 `reports/lexicon-review/`） |
| M3 补丁器实现（已完成） | 检测/备份/安装/还原/状态/重打/校验/日志/CLI 包装；适配 2.43.1 基线 | 补丁工具（当前 2.0.5；`minimal` 与 `full` 模式） |
| M4 回归与发布（已完成核心回归） | 按第 7 节完成核心验收与多场景回归；整理使用说明与免责声明 | 首个正式版本 `1.0.0` 及后续版本（版本历史见 `CHANGELOG.md`；测试记录见 `docs/testing.md`，剩余手工边界见 T-M4-01） |
| M5 持续维护 | 跟随 Antigravity 新版本适配词库与注入点 | 版本适配更新 |

## 9. 风险与缓解

| 风险 | 影响 | 缓解 |
| --- | --- | --- |
| 自动更新覆盖补丁或改变路径/哈希 | 汉化失效、注入点不匹配 | 版本/哈希 manifest + 重打命令 + 不安全版本拒绝 |
| 官方后续直接开启 `enable-i18n` | 补丁冲突或重复 | 检测官方已启用则自动退化为「只补缺口」，不重复注入 |
| 修改 `app.asar` 触发杀软/UAC 或破坏安装 | 用户安装失败、被隔离 | 原子写入、备份、签名/哈希自检、提供文档说明；不改 `language_server.exe` 降低风险 |
| Electron 默认菜单结构与 label 变化 | 菜单翻译或查找逻辑失效 | 以基线版本快照生成菜单模板，版本不匹配时降级为部分翻译或提示重适配 |
| 硬编码文案随版本变化 / 15.8 MB 主包替换困难 | 覆盖不全或更新即碎 | 以词库映射 + 加载期注入为主，避免直接改写主包；建立缺口清单与回归抽样 |
| 官方中文译文在个别页面不合适或含专有英文 | 观感不一致 | 以官方为准；仅在补充覆盖层做必要纠正并记录原因；术语表统一 |
| 官方词条版权/条款限制 | 分发受限 | 不随工具打包官方词条（运行时读取用户本机原有词条）；发布页声明与免责声明 |
| 多语言/自动切换行为不符合预期 | 用户被强制中文 | 保留官方语言设置与 `agy.locale`，提供切回英文与恢复「系统默认」 |
| 词库与注入脚本异常导致应用白屏 | 应用不可用 | 注入逻辑全量 try/catch + 超时降级；还原命令可用；发布前回归 |

## 10. 待确认事项（设计阶段细化）

1. ~~补丁工具的最终技术栈与形态：Node.js/TypeScript 脚本包 + `.cmd/.ps1` 包装，还是原生 PowerShell/Go 单文件？是否需要图形界面？~~ **已确认（2026-12-26）**：CLI（`agcn`）。**补充确认（2026-12-28）**：维持 CLI，不提供图形界面，也不提供 `.cmd`/`.ps1` 包装脚本。**Rust 重构（2026-12-29，v2.0.0）**：整套工具链改写为单一 Rust 二进制 `agcn` + 库 `antigravity_cn`，去除 Node.js 运行时与脚本包装；注入到应用内的运行时脚本仍为 JavaScript（应用为 Electron）。
2. 是否接受将主进程改动落在 `app.asar`（需要用户目录写入/可能触发 UAC）？在策略允许的前提下，是否进一步探索“不改 `app.asar` 的运行时替换主进程菜单/弹窗”方案作为轻量模式？
3. ~~是否计划提供常驻/启动前自动检查更新的守护模式（P1）？默认关闭还是安装时可选？~~ **已确认（2026-12-28）**：不提供守护模式；应用更新后由用户手动运行 `install`（已有 `repatch-after-update` 检测与提示）。
4. ~~词库审校流程与责任人：是否接受 AI 辅助初译 + 人工按术语表审校？是否需要保留术语表外的高频英文（如 `Skill`、`Sidecar`）。~~ **已确认（2026-12-28）**：接受 AI 辅助初译（2026-12-28 时词条均为 `ai-reviewed`），人工终审采用「抽查确认后统一改标 `reviewed`」流程；由用户按 `agcn review-lexicon --out <文件>` 生成的对照表抽查并确认后，再统一将词条状态改为 `reviewed`。
5. ~~发布与分发渠道、开源许可、以及是否声明“仅支持 Windows + 具体版本区间”的支持政策。~~ **已确认（2026-12-26）**：许可 MIT；仅 GitHub 仓库/Release 分发（不发布 npm）；支持政策仅 Windows 10/11 x64 + Antigravity `2.43.1`；首个正式版本 `1.0.0` 已于 2026-12-26 发布（此前 `0.9.0` 为预发布基线；见 §0 与 `docs/install-deploy.md` §7）。

> 状态说明：第 1 项技术栈已按单一 Rust 二进制 CLI 落地（v2.0.0 由 Node.js ESM 重构；维持 CLI，不提供 GUI/包装脚本）；第 2 项已采用改写 `app.asar` 的方案（`minimal` 与 `full` 模式，并经真实应用隔离回归）；第 3 项已确认不提供守护模式；第 4 项已确认「抽查确认后统一改标 `reviewed`」流程，当前等待用户抽查并确认（见 `docs/TASKS.md`）。

## 附录 A：关键路径与配置键速查

| 项 | 值 |
| --- | --- |
| 安装目录 | `%LOCALAPPDATA%\Programs\antigravity` |
| 主进程包 | `resources\app.asar`（主进程入口 `dist/main.js`，菜单 `dist/menu.js`，托盘 `dist/tray.js`，更新 `dist/updater.js`，预加载 `dist/preload.js`） |
| 内嵌 UI 服务 | `resources\bin\language_server.exe`（UI：`/`、`/main.js`、`/i18n/<locale>.json`） |
| 应用存储 | `%APPDATA%\Antigravity\app_storage.json` |
| 语言偏好键 | `agy.locale`（字符串，如 `zh-CN`；缺省/删除=跟随系统） |
| 自动语言横幅键 | `agy.i18n.autoLocaleBannerDismissed` |
| 自定义 flag 覆盖键 | `jetski.developer.customFlagOverrides`（JSON 字符串，含 `enable-i18n` 等） |
| 关键开关 | Mendel 实验 `enable-i18n`、`enable-developer-mode`；`window.__APP_CONFIG__.devMode` |
| 更新配置 | `resources\app-update.yml` |

## 附录 B：术语表

术语与译名统一以 `docs/glossary.md` 与 `locales/zh-CN/glossary.json`（30 术语与 8 条约定）为准，本文不重复维护；新增词条若与官方词条同义，须先在官方 `zh-CN.json` 中检索并沿用其译法。
