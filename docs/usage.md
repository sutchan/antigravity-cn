# 使用说明

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/usage.md` |
| 版本 | v1.9 |
| 日期 | 2027-01-01 |
| 状态 | 现行（当前版本 2.0.5；`minimal` 与 `full` 模式均可用） |
| 关联文档 | `docs/install-deploy.md`、`docs/faq.md`、`docs/glossary.md`、`docs/requirements.md` |

> **当前状态提示**：项目版本 `2.0.5`（Rust 重构版），补丁工具以单一 Rust 二进制 `agcn` 提供（词库、基线与运行时脚本编译期内嵌，运行时不依赖 Node.js），支持 `minimal`（官方 zh-CN 启用 + 渲染层缺口 DOM 翻译）与 `full`（主进程菜单/对话框/托盘/辅助页面汉化）两种模式；未逐项验证的手工边界见 `docs/testing.md` §2.3 与 §6。

## 1. 适用对象

| 对象 | 建议阅读 |
| --- | --- |
| 最终用户（中文界面使用 Antigravity） | §2、§3、§5、§6 |
| 词库维护者 | §4、`docs/glossary.md`、`docs/testing.md` §6.1 |
| 版本适配维护者 | §4.4、`docs/architecture.md`、`docs/testing.md` |

## 2. 最终用户使用指南

### 2.1 安装与首次启动

1. 确认本机已安装 Antigravity `2.43.1`（Windows 10/11 x64），并已安装 Rust ≥1.80（预编译二进制则无需 Rust）。
2. 完全退出 Antigravity（确认任务管理器中无 `Antigravity.exe`、`language_server.exe`）。
3. 在仓库目录运行补丁工具安装（命令与选项见 [`docs/install-deploy.md`](install-deploy.md) §3）：
   ```bash
   agcn install
   ```
4. 启动 Antigravity。首次加载期间可能短暂显示英文（官方 i18n 启用状态等待超时导致，见 `docs/faq.md`），随后自动切换为简体中文。
5. 系统显示语言为中文（`zh-CN`）时会自动选中简体中文；英文系统默认保持英文，可在设置中手动选择。

### 2.2 日常使用与语言切换

- **设置入口**：设置 → 外观 → 语言（界面元素 id：`appearance-language`）。下拉列表包含「系统默认设置」与官方支持的 31 种语言。
- **选择简体中文**：官方 i18n 将 `zh-CN` 持久化到 `%APPDATA%\Antigravity\app_storage.json` 的 `agy.locale`，即时生效。
- **切回系统默认**：在语言下拉中选择「系统默认设置」（官方会删除 `agy.locale` 键）；系统语言非中文时界面为英文。
- **切回英文**：在语言下拉中选择 `English`，或在系统默认下使用英文系统；补丁不影响官方语言切换能力。
- **自动切换横幅**：中文系统首次启用后，官方可能弹出「已根据您的系统设置将显示语言自动设为“简体中文”。」横幅，带「还原 / 关闭」按钮；关闭状态记录在 `agy.i18n.autoLocaleBannerDismissed`。
- **回复语言与界面语言独立**：设置中的「回复语言（Response Language）」控制 AI 回复语言，与界面显示语言无关，两者分别设置。

### 2.3 自动更新后的处理

Antigravity 会自动更新并整体替换安装目录，已打补丁会被覆盖或失效：

1. 等待自动更新完成，确认 Antigravity 已退出；
2. 重新运行 `agcn install`：识别到新版原版文件后进入 `repatch-after-update`，刷新备份并重打；
3. 若提示 `incompatible`（版本未适配或结构变化，退出码 10）：工具不会改动任何文件，请继续使用英文界面，等待适配版本发布后再重打。

工具数据目录（备份与清单）默认位于安装目录之外（`%LOCALAPPDATA%\antigravity-cn\`），不会随自动更新丢失。

### 2.4 还原英文与卸载

| 需求 | 操作 |
| --- | --- |
| 临时切回英文 | 设置 → 外观 → 语言 → 选择 `English`（或「系统默认设置」），无需卸载补丁 |
| 完全移除汉化 | 退出 Antigravity → 运行 `agcn uninstall` → 校验备份并逐字节恢复 `app.asar`（SHA-256 与原版一致） |
| 还原后 | 应用恢复为原版英文界面；用户会话、项目、登录态不受影响 |

`uninstall` 状态：`restored`（已还原并清理清单/备份）或 `cleanup-only`（应用已被更新替换，仅清理过期清单与备份，不覆盖新版文件）；未安装时退出码 14。详见 [`docs/install-deploy.md`](install-deploy.md) §4.2。

### 2.5 使用注意事项

- 安装/卸载/重打前**必须退出 Antigravity**；工具检测到进程运行会中止写入（退出码 11），不会强杀进程。
- 不要手工改写或替换 `resources\app.asar`、`language_server.exe`；不要手工设置 `localStorage['agy.locale']`（实测无效）。
- 不要手工删除工具数据目录（默认 `%LOCALAPPDATA%\antigravity-cn\`）中的备份与清单，否则无法校验或还原。
- 改写 `app.asar` 可能触发杀毒软件提示或 UAC 确认；请确认来源可信并允许操作（详见 `docs/faq.md`）。
- 汉化仅作用于本机展示层文案：不修改账号、网络请求、遥测与自动更新机制；`minimal` 模式不改写 `app_storage.json`。
- 本工具为**非官方**项目，与 Google 无任何关联；不提供账号破解、去限制或绕过授权功能；不随工具分发官方词条或 Antigravity 安装文件。

### 2.6 已知表现（非缺陷）

| 现象 | 说明 |
| --- | --- |
| 启动时短暂英文后切中文 | 官方等待 i18n 启用状态 1,500ms 超时后先以英文启动，实验值到达后自动切换；最终稳定为中文即符合预期。隔离新 profile 实测稳定耗时约 8.5～12.3 秒（含冷启动与引导页；真实已登录 profile 更快但未单独计时） |
| Windows 主窗口看不到原生菜单栏 | 应用使用 `titleBarStyle: 'hidden'`；菜单项出现在应用菜单/快捷键与托盘上下文菜单，使用 `full` 模式后显示中文 |
| 仍有少量英文 | 官方 zh-CN 词条（7,577 条）以外仍有缺口：渲染层缺口由补充词库（197 条）DOM 翻译覆盖；`full` 模式覆盖主进程壳层（菜单/对话框/托盘/辅助页面，`main.json` 270 条 + 字面量替换）；后端输出、Swarm 页面、旧版 IDE 及渲染层发起的通知文案不在范围 |
| 个别官方译文与习惯表达不同 | 以官方译文为准；确需纠正时在补充词库中做覆盖项并记录原因 |

## 3. 语言解析与配置

官方语言解析顺序（补丁不改变）：

```text
?locale= 查询参数 → agy.locale（持久化）→ window.__APP_CONFIG__.locale → 系统语言 → en
```

| 配置项 | 位置 | 取值与含义 |
| --- | --- | --- |
| `agy.locale` | `%APPDATA%\Antigravity\app_storage.json` | 如 `"zh-CN"`；缺省/删除 = 跟随系统；由官方设置页写入，补丁不改写 |
| `agy.i18n.autoLocaleBannerDismissed` | 同上 | 自动切换横幅关闭状态（`"true"`，官方写入） |
| 自动切换策略 | 官方实现 | `autoSwitchMode: "post_tos"`，登录/同意 ToS 后按系统语言自动切换 |
| 关键开关 | 语言服务器 Mendel 实验 | 补丁仅在本地 `GetMendelFlags` 响应帧补入 `enable-i18n`；不开启 `enable-developer-mode` / `devMode` |

补丁工具 manifest（`<data-dir>/manifest.json`）记录的 `configKeysChanged` 在 `minimal` 模式下为空数组。

## 4. 词库维护与版本适配

### 4.1 词库原则

1. **官方词条原样复用**：`/i18n/zh-CN.json` 的 7,577 条词条不被改写、不随工具打包，运行时读取用户本机文件。
2. **补充词库独立维护**：仅收录官方未覆盖的主进程/模板文案与渲染层缺口覆盖项；覆盖官方译文必须填写原因。
3. **译名统一**：先在官方 `zh-CN.json` 检索同义词条并沿用；无对应时按 `docs/glossary.md` 自译并登记术语。
4. **数据可核实**：文案、数量、路径均以实测/官方来源为准，不凭猜测写入。

### 4.2 补充词条流程

当前词库位于 `locales/zh-CN/`：`renderer-extra.json`（197 条）、`main.json`（270 条）、`glossary.json`（30 术语与 8 条约定）、`whitelist.json`（293 候选分类）。改动后必须运行 `agcn validate` 通过静态校验；词条当前为 `reviewed`（2027-01-01 全量复核后改标，记录见 `reports/lexicon-review/`）。

1. **提取**：从基线版本 `app.asar` 的主进程 UI 文件与内嵌 HTML 模板提取候选文案；从渲染层主包提取硬编码 JSX 候选。
2. **分类甄别**：区分最终用户可见文案与非目标内容（日志、调试、URL、代码片段、内部标识、第三方库内置、品牌/专有名词）；建立白名单（如 `Skill`、`Sidecar`）。
3. **初译**：对照官方词条与术语表翻译；保留占位符/变量、HTML 标签、快捷键文本与复数语义。
4. **审校**：按词条审校状态流转（待译 → 初译 → 已审校）；关键界面与高频文案必须人工复核。
5. **校验**：运行 `agcn validate`（键唯一非空、译文非空、占位符/变量一致、无非法控制字符、白名单与术语校验）。
6. **入库**：补充词库与术语表随提交入库，并在 `CHANGELOG.md [Unreleased]` 登记。

### 4.3 渲染层缺口词条的特殊要求

- 以精确匹配为主；仅对白名单化的 UI 字符串生效，聊天消息区、输入框、代码块默认跳过。
- 需要替换的属性：文本节点、`placeholder`、`title`、`aria-label`、`alt`；替换时保留首尾空白。
- 带变量的拼接句（如 `Current parameter: X`）需登记模板/正则规则并单独测试；不得使用宽泛全文替换。
- 可用 `data-agy-i18n-skip` 标记不需翻译的节点作为逃生口。

### 4.4 版本适配（Antigravity 更新或词库升级时）

1. 提取新版 `app.asar`，核对版本、文件哈希与注入锚点是否变化；
2. 更新适配清单（`manifests/baseline-<版本>.json`，含原始哈希与锚点）；
3. 运行 `agcn check-official --official-en <en.json> --official-zh <zh-CN.json>` 对比官方 `zh-CN.json` / `en.json` 键变化，报告受影响的自定义覆盖项（`missing-key` / `missing-en` / `missing-zh` / `en-changed`）与可迁入 `officialCovered` 的 `renderer-extra` 条目；输入文件只读，不修改、不打包官方词条；
4. 复跑 `cargo test --offline` 与沙箱回归（见 `docs/testing.md`），记录结果；
5. 发布适配更新并在 `CHANGELOG.md` 注明支持版本区间（当前支持政策：仅 Windows 10/11 x64 + Antigravity `2.43.1`）。

## 5. 诊断、日志与求助

### 5.1 诊断命令

```bash
agcn status [--json]     # 只读查看安装状态、当前哈希、版本、备份是否完好
agcn diagnose [--json]   # 只读输出环境、路径、基线、检测版本、锚点、运行中进程与状态
```

`diagnose` 输出包含：工具版本、平台、安装目录/数据目录/备份/清单/日志/基线路径、基线是否存在、基线信息、检测到的应用版本、锚点是否正常、运行中进程列表、当前状态与哈希摘要。`--version` 查看工具版本（当前 `2.0.5`），`--help` 查看全部选项与退出码。

`status` 可能返回 `not-installed`、`patched`、`cleanup-only` 或 `manifest-invalid`（清单损坏时附带 `manifestError`，不崩溃）；`--json` 模式下错误以 `{ "error": { "exitCode", "message" } }` JSON 输出到 stderr。卸载时若 `app.asar` 哈希与补丁记录不一致，会区分 `cleanup-only` 的 `already-original`（已是原版）/`app-updated`（版本变化）原因，同版本未知改动则保留备份与清单并以退出码 12 拒绝。工具日志位于 `<data-dir>/logs/patch.log`（默认 `%LOCALAPPDATA%\antigravity-cn\logs\patch.log`），不写入应用日志目录；日志仅记录操作与哈希，不记录账号、Cookie、Token，并对凭据字段与用户目录路径做脱敏（Bearer/Token/密码值替换为 `[redacted]`，用户目录替换为 `%USER%` 占位符）。

### 5.2 反馈问题时请提供

- Antigravity 版本（当前仅支持 `2.43.1`）与 Windows 版本；
- 补丁工具版本（`agcn --version`）与安装模式（`minimal` 或 `full`）；
- `agcn diagnose --json` 的脱敏输出或日志片段；
- 问题现象、复现步骤、期望与实际结果，必要时附截图（隐私信息打码）。

**禁止附带**：账号、Cookie、Token、CSRF Token、完整用户路径中的私人信息、会话/项目内容。

### 5.3 常见问题

先查阅 [`docs/faq.md`](faq.md)；仍未解决再提交问题。

## 6. 许可与免责声明

- 本项目代码与自译补充词库采用 [MIT 许可](../LICENSE)；官方 zh-CN 词条及 Antigravity 程序文件不包含在本项目中，其权利归 Google 所有，不适用本项目许可。
- 本项目为非官方个人/社区工具，与 Google 无任何关联，未获 Google 认可或授权；仅用于本机展示层文案的简体中文化，不提供账号破解、去限制或绕过授权功能。
- 分发渠道：仅通过 GitHub 仓库与 Release 发布（不含 Antigravity 官方文件）；不发布 npm 公共包。使用前请自行备份并遵守 Google 相关条款。
