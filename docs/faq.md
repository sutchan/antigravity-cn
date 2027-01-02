# 常见问题说明（FAQ）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/faq.md` |
| 版本 | v1.11 |
| 日期 | 2027-01-01 |
| 状态 | 现行（答案基于 Antigravity `2.43.1` 实测、`minimal` 与 `full` 真实应用隔离沙箱回归及 asar 副本生命周期验证；当前版本 2.0.5） |
| 关联文档 | `docs/usage.md`、`docs/install-deploy.md`、`docs/requirements.md`、`docs/m1-feasibility.md` |

## 一、项目定位与现状

### Q1：这个项目和 Google 是什么关系？

无任何关联。本项目是个人/社区维护的本地化工具，未获 Google 认可或授权，仅用于本机展示层文案的简体中文化，不提供账号破解、去限制或绕过授权功能。官方 zh-CN 词条不随工具打包，工具运行时读取用户本机应用已有文件；使用前请知悉并遵守 Google 相关条款。

### Q2：现在可以下载安装吗？

**当前版本 `2.0.5`（Rust 重构版），可从 [GitHub Releases](https://github.com/sutchan/antigravity-cn/releases) 下载 Windows 二进制 `agcn-v2.0.5-windows-x64.exe`（或源码包 / 仓库源码构建）**：工具为单一 Rust 二进制 `agcn`，词库、适配基线与注入脚本全部编译期内嵌，运行时不依赖 Node.js；`minimal`（官方 zh-CN 启用 + 渲染层缺口 DOM 翻译）与 `full`（主进程菜单/对话框/托盘/辅助页面）两种模式均可使用；`minimal` 与 `full` 均已通过真实应用隔离沙箱回归（`docs/testing.md` §2.1～§2.3）。实际命令与流程见 `docs/install-deploy.md` 与 `docs/usage.md`。

### Q3：支持哪些系统和 Antigravity 版本？

- 系统：仅 Windows 10/11 x64（macOS/Linux 不在支持范围）。
- 版本：**仅支持 Windows 版 Antigravity `2.43.1`**（对应 `manifests/baseline-2.43.1.json` 实测基线）；其他版本由工具返回 `incompatible`（退出码 10）并零写入拒绝，需等待适配更新。
- 上述支持政策已定稿（2026-12-26）；分发仅通过 GitHub 仓库/Release，不发布 npm 公共包。

### Q4：为什么不直接发布一个完整汉化安装包？

重打包完整发行版版权、更新与分发风险高（需求文档方案 D 已否决）。项目采用「本地补丁工具 + 增量补充词库」方案：可逆、可更新重打、最大化复用官方已有能力，且不随工具分发官方文件。

## 二、原理与界面表现

### Q5：为什么 Antigravity 明明内置了官方中文，默认却是英文？

应用已内置完整 i18n 框架与官方 zh-CN 语言包（`/i18n/zh-CN.json`，7,577 条，与英文键 100% 对齐），但被 Mendel 实验开关 `enable-i18n` 默认关闭，未对普通用户开放。补丁只需让该开关在渲染层生效，随即出现「设置 → 外观 → 语言」并自动跟随中文系统。

### Q6：为什么不用配置开关方案（写 `app_storage.json`）来启用？

实测该路径依赖 `devMode` 或 `enable-developer-mode` 实验生效，否则无效；且开启开发者模式会暴露开发者设置/环境信息，属不必要副作用。另外直接写 `localStorage['agy.locale']` 实测无效（i18n 从 storageService 读取）。因此采用 preload 主世界注入方案，只补 `enable-i18n` 一项。

### Q7：补丁会修改哪些文件？会动 `language_server.exe` 吗？

两种模式唯一改写的应用文件都是 `resources\app.asar`：`minimal` 在 `preload.js` 末尾追加自包含主世界注入装载（内联渲染层脚本，不依赖相对 `require`），并新增 `dist/agy-i18n-core.js`、`dist/agy-i18n-translator.js`；`full` 额外在 `dist/main.js` 两处锚点追加主进程壳层装载/菜单应用调用、新增 `dist/agy-i18n-main.js`/`agy-i18n-main-menu.js`/`agy-i18n-main-shell.js`，并替换 `dist/computer/computerTray.js`、`dist/computer/desktopTrayController.js` 的通知标题与托盘状态字面量。**不修改** `language_server.exe`（约 256 MB）、`Antigravity.exe`，也不改写 `app_storage.json` 与用户会话/项目数据。真实应用沙箱回归与 asar 副本验证期间真实安装目录全程未改动，SHA-256 复核一致。

### Q8：启动时为什么先看到英文，过几秒才变中文？

这是已知时序表现：官方 i18n 框架等待启用状态超时（1,500ms）后会先以英文启动，等实验值到达后再自动切换中文。隔离新 profile 沙箱实测启动到稳定中文约 8.5～12.3 秒（含冷启动与引导页；两次实测 8,548ms / 12,250ms）；真实已登录 profile 预计更快但未单独计时。只要最终稳定为中文、功能正常，不属于缺陷；验收以最终状态为准。

### Q9：界面语言和 AI 回复语言是同一个设置吗？

不是。「设置 → 外观 → 语言（Display Language）」控制界面文案（本项目汉化的对象）；「回复语言（Response Language）」控制 AI 回复所用语言，与界面语言无关，可分别设置。本项目不翻译模型回复内容。

### Q10：为什么装完还有少量英文？

官方 zh-CN 词条只覆盖渲染层通过消息 ID 调用的文案。以下内容仍可能为英文：

- 渲染层硬编码 JSX/拼接文案（前期静态分析约 247 条候选），由补充词库（`renderer-extra.json` 197 条）的 DOM 翻译层覆盖（`minimal` 模式已包含，真实页面合成节点已验证）；
- Electron 主进程（菜单、对话框、托盘、更新提示、向导、远程/设备/计算机使用页面，约 173 条候选 + HTML 模板整句），已由 `full` 模式覆盖（`main.json` 270 条 + 定点字面量替换；合成测试、asar 副本与真实应用隔离回归验证通过，见 `docs/testing.md` §2.3）；
- 以下属明确范围外，不在汉化目标内：AI 回复、后端日志/工具输出、第三方库内置文案、Swarm 实验页面、旧版 Antigravity IDE。

如果你在官方词条覆盖范围内看到英文，请携带版本与截图反馈。

### Q11：译文会修改官方词条吗？术语如何保持一致？

不会改写官方 `/i18n/zh-CN.json`，官方 7,577 条原样复用。仅对缺口做增量补充；确需纠正官方译文的，只能在补充词库中做独立覆盖项并记录原因。术语以官方 zh-CN 词条为准，新增术语登记在 `docs/glossary.md`。

## 三、语言切换与还原

### Q12：怎么切回英文或卸载汉化？

- 临时切回英文：设置 → 外观 → 语言 → 选择 `English`（或「系统默认设置」按系统语言解析），无需卸载补丁。
- 完全移除汉化：退出 Antigravity → 运行补丁工具卸载/还原。工具会校验备份哈希后逐字节还原 `app.asar`；不改写 `app_storage.json`，不误删用户原有设置。
- 卸载保护：若应用已被自动更新替换，工具只清理过期清单与备份，不会用旧备份覆盖新版文件。

### Q13：自动更新后中文失效了怎么办？

自动更新会整体替换安装目录，这是已知行为。更新完成后退出 Antigravity，重新运行补丁工具执行安装/重打即可：工具识别 `repatch-after-update` 后刷新备份并重新打补丁。若版本尚未适配，会返回 `incompatible` 且不改动任何文件，请先用英文界面等待适配版本。

### Q14：首次使用后弹出「显示语言已自动设为简体中文」的横幅，正常吗？

正常。这是官方 `post_tos` 自动切换逻辑：登录/同意 ToS 后按系统语言自动选择 `zh-CN` 并提示用户，可点「还原」或「关闭」；关闭状态持久化在 `agy.i18n.autoLocaleBannerDismissed`。补丁不改变该官方行为。

## 四、兼容、风险与安全

### Q15：会不会影响登录、账号、会话、网络请求或自动更新？

不会。补丁不修改鉴权、网络请求、Cookie、Token 与遥测逻辑，不触碰用户会话/项目数据；也不禁用自动更新。注入逻辑只处理本机回环 `127.0.0.1` 上 `GetMendelFlags` 的响应帧，不发起外部网络请求、不收集数据；失败时静默回退英文，不白屏。

### Q16：会不会被杀毒软件拦截或需要管理员权限？

改写安装目录内的 `app.asar` 存在触发杀软提示或 UAC 的可能（Antigravity 默认安装在用户目录 `%LOCALAPPDATA%\Programs\antigravity`，通常不需要管理员权限；自定义安装到受保护目录时可能需要）。缓解措施：不修改可执行二进制、原子写入、备份与哈希校验、提供完整还原。请只从可信来源获取工具，并确认工具版本与声明的哈希一致。

### Q17：为什么工具拒绝安装 / 提示不兼容？

常见原因：

1. Antigravity 正在运行：工具会中止写入，不会强杀进程；请完全退出（含托盘/后台）后重试。
2. 版本不在适配表或关键锚点缺失（如 `setupApplicationMenu` 结构变化）：工具零写入拒绝并保留原文件与备份，表示需要适配新版本，不要手工修改。
3. 安装目录无法写入或备份哈希损坏：检查目录权限与磁盘状态，必要时运行诊断 `agcn diagnose` 后 `uninstall` 还原（还原前会校验备份哈希）。
4. 退出码 `13` 且提示「进程检测超时：tasklist.exe 在 15 秒内未返回」：系统 `tasklist` 枚举异常（本机实测过枚举卡死），工具按「宁可拒绝写入」中止，未改动任何文件；请先重试一次，仍失败则重启「任务管理器」相关服务或重启系统后再执行，并可用 `agcn diagnose` 确认当前状态。

### Q18：卸载后文件真的和原来一模一样吗？

是设计要求：还原时先校验备份哈希，再用备份逐字节恢复，恢复后校验 SHA-256 与原始一致；M1 PoC 已验证 `byteIdenticalToBackup: true`。工具不改写 `app_storage.json`，用户原有设置保持不变。

### Q19：正式版工具会如何分发？是否开源？

已定稿（2026-12-26）：代码与自译补充词库采用 **MIT** 许可（见根目录 `LICENSE`）；仅通过 **GitHub 仓库/Release** 分发（不包含 Antigravity 官方文件与官方 zh-CN 词条），不发布 npm 公共包。详见 `README.md` 许可部分与 `docs/install-deploy.md` §7。

### Q20：如何反馈问题或参与词库维护？

- 反馈问题请附：Antigravity 版本、Windows 版本、补丁工具版本与模式、复现步骤、预期与实际结果、脱敏后的诊断/日志或截图；**不要附带账号、Cookie、Token、CSRF Token 或会话内容**。
- 参与词库维护请先阅读 `docs/usage.md` §4、`docs/glossary.md` 与 `docs/development.md`，按补充词条流程提交并确保通过词库校验。

### Q21：怎么知道官方出了新版本、需不需要重新适配？

```bat
node scripts/check-official-version.mjs
```

脚本读 `manifests/baseline-*.json` 里的适配基线版本，再去官方下载页取最新版徽章比对：`0` = 与基线一致（不用动）、`1` = 有新版本（会打印三步跟随流程）、`2` = 查询失败（网络问题，稍后重试）。它只发一次只读 GET，不写任何文件、不上传数据；`--json` 输出结构化结果，`--selftest` 可在完全离线的机器上自检解析逻辑。详见 `docs/testing.md` §2.11。

### Q22：发版前需要人工核对什么？会不会误发布？

```bat
node scripts/pre-release.mjs
```

脚本只读核对 18 项（含源码包与 `HEAD` 不一致的漂移检测）：版本号三处一致、`CHANGELOG` 有对应版本小节且保留 `[Unreleased]`、README 徽章与状态标题、`dist/` 三件产物与 `build-report.json` 的版本/夹具标记、关键文档的版本示例。任一项 FAIL 即 `exit 1`。**它不会创建 tag、不会推送、不会发布**，只在全部通过时把 tag 命令打印出来并标注「不可撤回」——是否发版仍由维护者手动决定。对照 `docs/install-deploy.md` §7。

### Q23：为什么仓库里没有 v2.0.0 / v2.0.1 / v2.0.3 / v2.0.4 的 tag？

这四版都真实发布过（见 `CHANGELOG.md` 对应小节），但**当时只推送到 `main`、没有打 tag**，因此 GitHub 上没有它们的 tag 与 Release。现在**不建议补打**：补打的 tag 会指向当前 `main` 上的某个提交，而该提交的落地页、README 徽章与 `dist/` 产物早已是 `2.0.5`，语义上是错的；同时 `release.yml` 会因此尝试为旧版本号重新构建并发布 Release。现行只存 `v1.0.0`～`v1.0.5`、`v2.0.2`、`v2.0.5` 共 8 个 tag，后续版本保持「每版一 tag」连续递增，历史缺口以本节与 `CHANGELOG.md` 为准。
