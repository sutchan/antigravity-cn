# 测试说明

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/testing.md` |
| 版本 | v2.11 |
| 日期 | 2027-01-01 |
| 状态 | 现行（Rust 自动化测试：18 个测试套件 / 0 失败；当前版本 2.0.5；§2.8 已用 Rust 版 `agcn` 在真实应用沙箱复验 T-MENU-04 与 T-SAFE-04，§2.9 完成 T-SAFE-05 全量哈希对比，§2.10 完成官方词条真实语料核对与进程检测超时复验，§2.11 给出官方新版本跟随的轻量检查脚本；其余手工边界未逐项验证，见 §2.3、§2.7、§2.8 与 §6） |
| 关联文档 | `docs/requirements.md` §7、`docs/m1-feasibility.md`、`docs/architecture.md`、`docs/glossary.md` |

## 1. 测试目标与原则

1. **验证可逆性**：安装/卸载后文件哈希逐字节一致、用户配置键不被误删。
2. **验证更新兼容**：应用更新后能识别并重打，不兼容版本零写入拒绝。
3. **验证汉化效果与不破坏功能**：官方 zh-CN 启用、主进程与缺口文案中文显示，登录/会话/终端/文件操作/更新检查等核心流程正常，无白屏崩溃。
4. **沙箱隔离**：一切会改写文件的验证均在 `.tmp/` 沙箱副本与隔离数据目录中进行；**严禁改动真实安装目录与用户数据**。
5. **证据优先**：测试结论必须来自实际命令输出、哈希、CDP 断言或截图；未执行的项标注「未验证」，不得推断为通过。

## 2. 当前测试状态

截至 2026-12-29（项目版本 2.0.2，Rust 重构版；M1/M2/M3 完成，M4 `minimal` 真实 CDP 沙箱回归、`full` 真实应用隔离回归与故障注入/网络抓包/DOM 抽样在 Node 版时期完成并保留证据；同日另以 Rust 版 `agcn` 在真实应用沙箱复验 T-MENU-04 与 T-SAFE-04，见 §2.8）：

| 项 | 状态 |
| --- | --- |
| 自动化测试套件（`tests/*.rs`） | 15 个集成测试文件 / 74 用例，`cargo test --offline` 全绿：`cli_hardening`（7）、`cli_lifecycle`（7）、`cli_rollback`（3）、`cli_rollback_resilience`（1）、`core_hardening`（5）、`full_build`（7）、`landing`（3）、`lexicon_tools`（5）、`locale_validation`（6）、`main_literals`（3）、`maintenance_scripts`（7）、`official_check`（4）、`runtime_contract`（7）、`runtime_static`（5）、`tool_commands`（4） |
| CI 配置 | `.github/workflows/ci.yml`：push/PR 到 `main`/`develop` 时于 `windows-latest` / Rust stable 运行 `cargo fmt --all -- --check`、`cargo clippy --locked --all-targets -- -D warnings`、`cargo test --locked`、`cargo run --locked -- --version`、`cargo run --locked -- build-patch` 并上传构建产物与报告；`release.yml` 在 `push tag v*` 时校验标签与 `VERSION`、运行测试与构建、编译 release 二进制并发布资产，详见 §10 |
| 词库静态校验 | `src/locale_validate.rs`（`agcn validate`）：校验 `locales/zh-CN/` 四份词库（结构、占位符、术语、白名单、候选覆盖自洽），当前通过：renderer-extra 197、main 270、glossary 30 术语、whitelist 293 候选 |
| 工具子命令端到端 | `tests/tool_commands.rs`：`--version`/`--help`/无参数、`validate`、`check-version`、`build-patch`（报告与源码 zip）以编译产物子进程真实运行 |
| 运行时静态契约 | 无 JS 引擎依赖下，Node 版 `node:vm` 行为测试转为 `tests/runtime_static.rs` 与 `tests/runtime_contract.rs` 的静态断言（钩子符号、跳过标签集、回环限制、词典译文、模板标记展开、`src/js_sanity.rs` 结构配对检查） |
| M1 沙箱 PoC 实测 | 已完成（Node 版时期，证据见 `docs/m1-feasibility.md`）：官方中文启用、主进程菜单重建、补丁生命周期与 DOM 翻译层 |
| M4 真实应用 CDP 沙箱回归（`minimal`） | 已完成（2026-12-26，证据见 §2.1）：真实 2.43.1 安装目录复制到 `.tmp/` 沙箱，`lang=zh-CN`、页面中文、DOM 翻译与跳过规则通过，真实目录哈希前后一致 |
| `full` 模式真实 asar 副本沙箱 + 真实应用隔离回归 | 已完成（2026-12-26，证据见 §2.2～§2.3）：9 项 `modifiedFiles`、两处锚点注入与 3 个模块无占位残留、字面量替换生效、卸载逐字节还原；隔离沙箱中加载遮罩、Hub 引导页与主进程菜单树通过 |
| 故障注入/网络抓包/运行时 DOM 抽样 | 已完成（2026-12-28，证据见 §2.7）：T-SAFE-01 通过；T-SAFE-02 通过；T-DOM-05/06 引导页段 19/19 通过；该轮真实 `zh-CN.json` 请求失败拦截未取得有效证据（当时标「部分」，已于 2.0.1 周期复验通过，见 §2.8） |
| 故障注入降级与真实 `zh-CN.json` 拦截复验（2.0.1） | 已完成（2026-12-29，证据见 §2.8）：Rust 版 `agcn` 在真实应用沙箱完成 T-MENU-04 通过（`v4-menu-fault.asar` 三钩子均抛错，官方英文菜单与 role/accelerator 完整保留、无崩溃无白屏、异常 0）与 T-SAFE-04 通过（Fetch 拦截 `zh-CN.json` 后自动回退官方 `en.json`，页面英文无白屏、主进程菜单仍为中文）；真实安装目录三文件哈希与 `.gemini` mtime 前后一致 |
| `agcn check-official` 真实语料核对（T-LOC-06 / T-M5-01） | 已完成（2027-01-01，证据见 §2.10）：真实 2.43.1 官方 `en.json`/`zh-CN.json` 各 7,577 键，`officialCovered` 44 项 / 89 个消息 ID 无变化；`newlyCovered` 唯一提示 `Delete` 判定保留在 `renderer-extra` |
| 进程检测超时（`tasklist` 卡死） | 已修复并实机复验（2027-01-01，证据见 §2.10）：修复前 `agcn install` 无限挂起；中间态（仅加超时）18.1 秒中止、退出码 `13`、零写入；改为按镜像名过滤查询后，沙箱 `diagnose → install → status → 重复 install → uninstall → 再次 uninstall(14)` 全链路复跑通过、`app.asar` 逐字节还原 |
| 真实安装目录复核 | 历次沙箱回归前后一致：`app.asar` `8f9bc53c…7703d2`、`Antigravity.exe` `ecaae62e…c5bca2cf`、`language_server.exe` `4983d9bd…7b58152674` 未变化；真实 `.gemini` mtime 仍为 `2026-08-12T15:38:59.0727954Z` |
| v2.0.0 Rust 版验证范围 | 自动化测试与 `agcn build-patch` 基于 `src/fixtures.rs` 合成夹具（`tests/` 内断言覆盖 minimal/full 安装、幂等、诊断、卸载、回滚、模式切换、损坏清单与不兼容拒绝）；2.0.1 周期已用 Rust 版 `agcn`（`install --mode full`）在真实应用沙箱复验 T-MENU-04 与 T-SAFE-04（§2.8），其余真实应用回归证据仍沿用 §2.1～§2.3、§2.7 |
| 未验证边界 | 真实 NSIS 自动更新流程（以「新版原版 asar 整体替换」模拟）；已登录真实 profile 的设置页/横幅/菜单点击与聊天区 DOM 抽样；系统对话框、托盘点击与系统通知弹出；SSH/远程/设备授权/计算机使用问答；WSL 菜单项（本机安全策略阻止应用启动 `wsl.exe`，见 §2.8）；真实应用中 JS 运行时的动态行为（无 JS 引擎，仅静态契约 + 真实应用运行时段证据） |

> **v2.0.0 测试迁移说明**：原 Node 版 25 个 `tests/*.test.mjs`（74 用例）在 Rust 版重构为 13 个 `tests/*.rs`（62 用例）。其中依赖 `node:vm` 的「翻译核心行为」「菜单/壳层假 Electron 对象行为」测试改为静态契约断言（`tests/runtime_static.rs`）；`inject_build` 的锚点/重复/缺失/balance 校验在 `tests/full_build.rs`、`tests/main_literals.rs` 与 `tests/runtime_contract.rs` 中直接对 Rust 构建函数执行；其余生命周期、回滚、加固、词库校验、审校/审计与端到端命令测试保持等价覆盖。历史 Node 版时期的真实应用证据（§2.1～§2.7）仍为当前发布的有效记录；2.0.1 周期由 Rust 版 `agcn` 在真实应用沙箱取得的证据见 §2.8。

### 2.1 M4 真实应用 CDP 沙箱回归记录（2026-12-26，Node 版时期）

**环境**：Windows 11 IoT Enterprise LTSC 2024 x64；Antigravity 2.43.1（真实安装目录 `%LOCALAPPDATA%\Programs\antigravity`，测试期间真实应用运行中未关闭、未改动）。

- 沙箱复制：`robocopy` 完整复制安装目录到 `.tmp/m4-sandbox/antigravity`（655 MB，7.7 秒；沙箱 `app.asar` SHA-256 与真实一致 `8f9bc53c…7703d2`）。
- 进程检测（T-PAT-07）：真实应用运行中对沙箱执行安装 → 退出码 11，提示「检测到 Antigravity 相关进程正在运行：Antigravity.exe、language_server.exe」，沙箱 `app.asar` 哈希未变（零写入）。
- 沙箱安装（T-PAT-01/T-PERF-01）：注入空进程检测执行 `install` → 926 ms，`status: patched`、`appVersion: 2.43.1`、`mode: minimal`，`backupSha256` 等于原始哈希；重复安装 `already-patched`（零写入）；`status` 为 `patched`、`backupIntact: true`。
- 缺陷发现与修复：Electron 默认 sandbox preload 不支持 `require("./agy-i18n-core.js")` 相对模块 → 主世界脚本以 JSON 字面量内联进 `dist/preload.js` 装载片段，`tests/runtime_contract.rs` 保留「preload 内联且无相对 require」静态断言。
- CDP 回归（T-I18N-01/T-DOM-01～04）：两次修复后稳定耗时 12,250 ms / 8,548 ms；`document.documentElement.lang === "zh-CN"`、`chrome.i18n.getMessage("1116840515626027528") === "语言"`、页面为中文引导页、`wsHook=true`、`domHook=true`、未捕获异常 0。
- DOM 探针：`<button>Archive Workspace</button>`→`归档工作区`；`placeholder="System Settings"`→`系统设置`、`title="Open in Code Search"`→`在代码搜索中打开`；`data-agy-i18n-skip` 与 `<pre>` 保持英文；`"  Render failed  "` 空白保留为 `"  渲染失败  "`。
- 卸载还原（T-PAT-05）：`status: restored`，沙箱 `app.asar` 恢复 `8f9bc53c…7703d2`；真实目录三文件哈希一致。

**限制**：仅重定向 `APPDATA`/`LOCALAPPDATA` 与 `--user-data-dir` 不足以隔离语言服务器（会读写真实 `%USERPROFILE%\.gemini\antigravity`），后续必须同时重定向 `USERPROFILE`/`HOME`；隔离新 profile 停在引导/登录页，设置页语言切换与自动横幅未覆盖。

### 2.2 M3 full 模式主进程壳层测试记录（2026-12-26，Node 版时期）

- 自动化层面（Rust 版等价覆盖在 `tests/full_build.rs`、`tests/main_literals.rs`、`tests/runtime_static.rs`）：主进程模板标记与结构平衡、`inject_main_shell` 锚点唯一性与重复/缺失拒绝、`minimal` 不改 `main.js`、`full` 写入两处钩子与 3 个模块、通知标题/托盘状态字面量替换、`full` 沙箱安装/幂等/诊断/卸载与不兼容/缺锚点/模式切换拒绝。
- 真实 2.43.1 asar 副本沙箱：`install --mode full` 退出码 0，`modifiedFiles` 9 项（`dist/agy-i18n-core.js`、`dist/agy-i18n-main-menu.js`、`dist/agy-i18n-main-shell.js`、`dist/agy-i18n-main.js`、`dist/agy-i18n-translator.js`、`dist/computer/computerTray.js`、`dist/computer/desktopTrayController.js`、`dist/main.js`、`dist/preload.js`）；`diagnose` `anchorsOk: true`；`uninstall` `restored` 且 SHA-256 还原；真实安装目录哈希前后一致。

### 2.3 M4 full 模式真实应用隔离回归（2026-12-26，Node 版时期）

- 隔离沙箱启动真实 `Antigravity.exe`（`--remote-debugging-port` + `--inspect`）：加载遮罩 `lang: zh-CN`、窗口按钮 title 为最小化/最大化/关闭；Hub 引导页 8.7～10.5 秒就绪，`lang: zh-CN`，中文引导页，两个 hook 均为 true；主进程菜单树顶层「文件/编辑/视图/窗口」与子项全中文，role/accelerator 保留，5 个 `dialog.*` 方法包装标记为 true；主进程辅助页 `lang="zh-CN"`、整句中文、`Reopen Locally`→`在本地重新打开`、`Open in Code Search` 不误译。
- 发现并修复 `Open {appName}` 单词字面量模板误伤（`runtime/translator.js` 约束占位符值不得以小写单词开头；Rust 版以 `tests/runtime_static.rs` 静态契约与词库断言保留）。
- 卸载还原 `restored` 且哈希一致；再次卸载退出码 14。
- 未验证边界：设置页/横幅/已登录界面、真实系统对话框、托盘点击与系统通知、SSH/远程/设备授权/计算机使用问答、WSL 菜单项；详见 §6 与 `docs/TASKS.md` T-M4-01。

### 2.4 M4 剩余可执行边界补齐（2026-12-26，Node 版时期）

- **回滚与配置键保护（T-PAT-08/09）**：`src/install.rs` 的 `InstallDeps` 支持注入 `atomic_write` / `remove_if_exists` / `list_processes`（默认真实实现，不暴露 CLI 绕过开关）；`tests/cli_rollback.rs` 覆盖补丁后哈希校验失败回滚（退出码 12、沙箱 `app.asar` 恢复原哈希、备份/清单/临时文件清理、随后可重新安装并卸载还原）、备份哈希不符拒绝并回滚、安装/卸载不改 `AppData/Antigravity/app_storage.json` 且 `manifest.configKeysChanged` 为空；`tests/cli_rollback_resilience.rs` 覆盖回滚步骤（备份清理）失败隔离与日志记录。
- **启动耗时对照（T-PERF-02）**：同一宿主机下原版与 `full` 补丁版沙箱对照，全新 profile 11,550 ms vs 11,160 ms，持久 profile 热启动 4 组中位数 8,935 ms vs 8,184 ms，补丁版未测得更慢（增量 ≤1 秒目标满足；差值受高负载噪声影响不归因于补丁）；常驻内存增量未单独计量；`app.asar` 8,688,903 → 8,811,522 字节（+122,619 字节，约 +1.41%）。
- **单词字面量模板风险扫描（T-DOM-06 静态）**：`main.json` 270 条中占位符模板 74 条，单词字面量模板仅 1 条 `tray.menu.openApp`（`Open {appName}`），由 `translator.js` 约束与静态断言覆盖；`renderer-extra.json` 为精确词典，不参与模板匹配。

### 2.5 高危运行时缺陷修复（1.0.2）

base64 data URL 乱码、WebSocket 仅限回环、移除原生 `MenuItem` 的 `Proxy` 包装三项修复已归档至 `CHANGELOG.md` [1.0.2]；Rust 版对应静态契约见 `tests/runtime_static.rs`（回环限制、跳过规则、钩子符号）与 `tests/runtime_contract.rs`（translator 展开与结构平衡）。

### 2.6 中低危加固与辅助审计/审校工具（1.0.3）

中低危加固（asar 边界校验复用、原子写入与日志脱敏、回滚容错与清单/卸载判定、CLI `--json` 错误输出）与辅助工具（词库审校、M4 边界静态审计）在 Rust 版由 `src/audit.rs`、`src/review_lexicon.rs`、`src/locale_validate.rs` 实现，回归用例见 `tests/core_hardening.rs`、`tests/cli_hardening.rs`、`tests/cli_rollback_resilience.rs`、`tests/lexicon_tools.rs`。

### 2.7 故障注入、网络抓包与运行时 DOM 抽样（1.0.5，2026-12-28，Node 版时期）

**环境与沙箱**：Windows 11 IoT Enterprise LTSC 2024 x64；真实安装目录完整复制到系统临时目录独立沙箱（因 E 盘临时空间一度耗尽，结束后整目录删除）；每个场景独立 `USERPROFILE`/`HOME`/`APPDATA`/`LOCALAPPDATA` + `--user-data-dir` + `--remote-debugging-port`；真实安装目录与真实 `.gemini` 全程未触碰。

**故障变体**（在 `patched.asar` 基础上生成，仅用于沙箱）：

| 变体 | 构造 | 结果 |
| --- | --- | --- |
| `v1-fault-all.asar` | preload 内联主世界脚本与 `agy-i18n-main.js` 整体替换为抛错脚本 | 回退英文正常启动、无白屏，仅 1 条预期异常（T-SAFE-01 通过） |
| `v2-dict-empty.asar` | 主世界词典与 `MAIN_PAIRS` 置空 | 官方中文正常、DOM 层停用、无异常（T-SAFE-04 变体通过） |
| `v3-fallback-en.asar` | 去掉 flags/WebSocket 包装且词典清空、`MAIN_PAIRS=[]` | 回退官方 `en`、无白屏（T-SAFE-04 变体通过） |
| `v4-menu-fault.asar` | `agy-i18n-main-menu.js` 菜单/托盘/应用菜单函数均抛错 | 该轮**已生成未运行**；2.0.1 周期已运行并通过（T-MENU-04，见 §2.8） |

**真实 `zh-CN.json` 请求失败拦截（1.0.5 轮）**：因宿主机 CPU 持续 100% 负载下应用本地服务未就绪（仅 Document 请求、`Missing LS CSRF token cookie`），该轮未取得有效回退证据，**当轮不计为通过**；2.0.1 周期低负载复验通过（T-SAFE-04，见 §2.8）。

**网络抓包与存储核对（T-SAFE-02）**：原版/补丁/故障场景请求主机集合一致（仅本机回环与 `fonts.googleapis.com`/`fonts.gstatic.com`）；WebSocket 均为回环 `connect-websocket`，含 `enable-i18n` 帧为 0；`document.cookie` 为空、叠加 Cookie 0 个、`localStorage` 仅官方 `agy_session_csrf_token`、`sessionStorage` 空；运行时脚本静态审计无网络/存储 API。

**运行时 DOM 动态抽样（T-DOM-05/06，真实引导页 19/19 通过）**：动态插入文本、`placeholder/title/aria-label` 属性、`characterData`、`replaceChildren` 均被翻译；`PRE`/`contenteditable`/`data-agy-i18n-skip`/`TEXTAREA`/嵌套跳过保持英文；整句、半句、中英混合、路径、品牌、模板 `Open {appName}` 不误译；首尾空白保留。

### 2.8 T-MENU-04 与 T-SAFE-04 真实应用沙箱复验（2026-12-29，2.0.1）

**环境与基线**：Windows 11 IoT Enterprise LTSC 2024 x64；Antigravity 2.43.1（真实安装目录 `%LOCALAPPDATA%\Programs\antigravity`，测试期间未改动）。真实基线：`app.asar` 8,688,903 B / SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`、`Antigravity.exe` 246,746,776 B / `ecaae62e…c5bca2cf`、`resources\bin\language_server.exe` 256,059,616 B / `4983d9bd…7b58152674`、真实 `.gemini` mtime `2026-08-12T15:38:59.0727954Z`。

**本轮门禁实测（QA 独立复跑，2026-12-29）**：`cargo fmt --all -- --check` → 0；`cargo clippy --offline --all-targets -- -D warnings` → 0；`cargo test --offline --locked` → 0（13 个集成测试文件 / 62 用例，逐文件计数与 §2 状态表一致）；`cargo run --offline --locked -- build-patch` → 0（`minimal` 1101 B → 92627 B、`full` 1101 B → 127632 B，`patchedSha256` 与 `docs/STATE.md` §4 记录一致）；`dist/agcn-v2.0.1-windows-x64.exe` 的 `--version`（2.0.1）/`check-version`/`validate`/`audit-boundaries` 均通过。宿主机可用空间：E 盘 208.6 GB、C 盘 23.3 GB；本机 MSVC 实测版本 `14.44.35207`（`docs/STATE.md` §3 已校准）。

**沙箱构造**：真实安装目录完整复制到 `.tmp/sb1/app`（458 文件 / 653.4 MB）；新构建 `agcn.exe install --mode full --install-dir … --data-dir … --json` 退出码 0：`status=patched`、`appVersion=2.43.1`、`patchedSha256=eda67063c601961cf447e748a977e680c2a477a81e2b503bb759382b8bef5d92`、`modifiedFiles` 9 项。两个场景各自独立重定向 `USERPROFILE`/`HOME`/`APPDATA`/`LOCALAPPDATA`/`TEMP` 并传 `--user-data-dir`，清除 `*_PROXY`；CDP 连接 `Runtime`/`Page`/`Network`/`Log`（zh-fail 场景另加 `Fetch`）；主进程 Inspector 经 `process.mainModule.require("electron")` 回读菜单树。

**T-MENU-04（主进程菜单钩子抛错降级）→ 通过**：在补丁后 asar 基础上，将 `dist/agy-i18n-main-menu.js`（7,261 B，与仓库 `runtime/main-menu.js` 同尺寸）同尺寸替换为 `patchMenu`/`patchTray`/`applyApplicationMenu` 均抛错并累加 `global.__AGCN_V4_MENU_FAULT__` 的故障模块（759 B + 尾部空格补齐，asar 头与其他条目偏移不变），得 `v4-menu-fault.asar`（8,815,446 B / SHA-256 `5ba3b205704fce690827824e3a833f59b39cb7bea0368715ed9d69df81d4c12f`），仅写入沙箱 `resources/app.asar`。

- 启动：`stableAtMs=9,370 ms`，探针总耗时 9,384 ms；无崩溃、无白屏。
- 故障注入命中：`global.__AGCN_V4_MENU_FAULT__ = {patchMenu: 1, patchTray: 1, applyApplicationMenu: 1}`——三个钩子均被实际调用并抛错，与 `runtime/agy-i18n-main.js` 的调用点（`install()` → `patchMenu`/`patchTray`，`applyMenu()` → `applyApplicationMenu`）一一对应。
- 主进程菜单树（`menuPresent=true`，官方英文菜单完整保留）：顶层 `File`(`filemenu`, 2 子项) / `Edit`(`editmenu`, 9) / `View`(`viewmenu`, 10) / `Window`(`windowmenu`, 3)；role 与 accelerator 保留（`New Window CmdOrCtrl+Shift+N`、`Undo CommandOrControl+Z`、`Force Reload Shift+CmdOrCtrl+R`、`Toggle Developer Tools Ctrl+Shift+I`、`Toggle Full Screen F11`、`Minimize CommandOrControl+M`、`Close CommandOrControl+W` 等）；5 个 `dialog.*` 包装标记均 true（对话框包装来自 `runtime/main-shell.js`，不受菜单模块抛错影响）；`app.getLocale()=zh-CN`。
- 页面：`href=http://127.0.0.1:57170/onboarding`、`lang=zh-CN`、`title=Antigravity`、`textLen=51`、中文字符 23，文本「欢迎使用 Antigravity 使用 Google 账号继续 使用企业 SSO 遇到问题？请告诉我们」；`wsHook=true`、`domHook=true`。
- 异常与网络：`Runtime.exceptionThrown=0`、`consoleErrors=0`；`requestCount=5`，请求主机仅 `127.0.0.1:57170`、`fonts.googleapis.com`、`fonts.gstatic.com`；`i18n/zh-CN.json?v=ab5ba791` 正常请求。
- 存储：`document.cookie=""`、`Network.getCookies=0`；`localStorage` 仅官方 `agy_session_csrf_token`；`sessionStorage` 空。

**T-SAFE-04（真实 `zh-CN.json` 请求失败回退官方 `en`，低负载复验）→ 通过**：CDP `Fetch.enable` 仅匹配 `*zh-CN.json*`，命中即 `Fetch.failRequest(errorReason="Failed")`，并以 `Page.reload(ignoreCache:true)` 保证拦截首次请求；本地服务已就绪（`http://127.0.0.1:48776/`）。

- 启动：`stableAtMs=9,214 ms`，探针总耗时 9,228 ms。
- 拦截与回退：命中 1 次 `http://127.0.0.1:48776/i18n/zh-CN.json?v=ab5ba791`（XHR，`atMs=7,382`）→ `net::ERR_FAILED`；应用随后自动请求 `http://127.0.0.1:48776/i18n/en.json?v=ab5ba791` → HTTP 200。
- 页面：`href=http://127.0.0.1:48776/onboarding`、`lang=en`、中文字符 0、`textLen=90`，文本「Welcome to Antigravity Continue with Google Use enterprise SSO Having trouble? Let us know」，无白屏；`wsHook=true`、`domHook=true`。
- 异常与网络：`Runtime.exceptionThrown=0`、`consoleErrors=0`；仅 1 条预期 Chromium 错误日志 `Failed to load resource: net::ERR_FAILED`；`requestCount=10`，请求主机仅 `127.0.0.1:48776`、`fonts.googleapis.com`、`fonts.gstatic.com`。
- 存储：`document.cookie=""`、`Network.getCookies=0`；`localStorage` 仅官方 `agy_session_csrf_token`；`sessionStorage` 空。
- 主进程菜单仍为中文「文件/编辑/视图/窗口」（role/accelerator 保留）：渲染层官方词库请求失败只回退渲染层语言，主进程汉化（内嵌 `main.json`）不受影响。

**缺陷与环境备注**：本轮未发现产品源码缺陷，未改动源码、测试或词库（文档回填见 `CHANGELOG.md` [Unreleased]）。沙箱安全策略拦截应用尝试启动 `wsl.exe`（`main.log` `spawn EPERM` / `PROGRAM BLOCKED BY SECURITY POLICY`），与 T-MENU-03 的已知限制一致，不影响上述两场景结论。

**清理与真实目录核对**：`RESIDUAL_PROCS=0`；`.tmp/` 全部删除（`TMP_REMAINING=0`）。真实安装目录复核未变（QA 本轮再次独立复核一致）：`app.asar` 8,688,903 B / `8f9bc53c…7703d2`、`Antigravity.exe` 246,746,776 B / `ecaae62e…c5bca2cf`、`language_server.exe` 256,059,616 B / `4983d9bd…7b58152674`、`.gemini` mtime `2026-08-12T15:38:59.0727954Z`；`Antigravity`/`language_server`/`wsl` 残留进程 0。

**证据留档说明**：按 `PROMPT.md` 的清理要求，沙箱目录与变体 asar 已在当轮整目录删除（`v4-menu-fault.asar`、CDP 探针脚本与日志为临时产物，未入库），本节数值取自当轮执行日志。QA 本轮可独立复核的部分已复核：全量门禁、真实安装目录三文件哈希与 `.gemini` mtime、`runtime/main-menu.js` 7,261 B 与 `runtime/agy-i18n-main.js` 三处钩子调用点，以及对话框包装位于 `runtime/main-shell.js`（与「三钩子均抛错但 5 个 `dialog.*` 仍 true」的记录自洽）。

### 2.9 T-SAFE-05 全量哈希对比（2027-01-01，2.0.4）

**目的**：补齐 T-SAFE-05「全流程无用户会话/项目数据改动」的剩余边界——此前仅核对关键文件哈希与 `.gemini` mtime，本轮对真实安装目录与真实用户数据目录做**全量文件 SHA-256 对比**。

**环境与隔离**：Windows 11 IoT Enterprise LTSC 2024 x64；Antigravity 2.43.1；`target/debug/agcn.exe`（`--version` = 2.0.4）；无 Antigravity / language_server 进程运行。真实安装目录完整复制到 `.tmp/safe05/antigravity`（458 文件 / 655 MB，robocopy 退出码 1 表示复制成功），复制后与真实目录全量哈希逐行一致（`COPY_IDENTICAL`）；数据目录使用独立 `.tmp/safe05/data`；未启动应用、未修改真实安装目录与 `.gemini`。

**全量哈希口径**：递归遍历目录内全部普通文件（含隐藏文件与所有子目录），逐文件计算 `size + SHA-256`，按相对路径排序输出 JSONL；`diff -q` 比较前后清单。

**执行链路与结果**：

1. 基线哈希：真实安装目录 458 个文件、真实 `%USERPROFILE%\.gemini` 28,485 个文件，分别记录前后清单（`.tmp/safe05/`，验证后删除）。
2. `agcn diagnose --install-dir <沙箱> --data-dir <沙箱数据> --json` → 退出码 0：`toolVersion=2.0.4`、`detectedVersion=2.43.1`、`anchorsOk=true`、`runningProcesses=[]`、`status=not-installed`。
3. `agcn install --mode full --install-dir <沙箱> --data-dir <沙箱数据> --json` → 退出码 0：`status=patched`、`appVersion=2.43.1`、`originalSha256=8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`、`backupSha256` 与 original 一致、`patchedSha256=8c68e8f5ab5585d105f048a1e7e4c8cd0663b0a35d15817668cbf5392babe4dc`、`modifiedFiles` 9 项、`configKeysChanged=[]`。
4. `agcn status --json` → 退出码 0：`status=patched`、`backupIntact=true`、`mode=full`、`currentSha256 == patchedSha256`。
5. 再次 `agcn install --mode full` → 退出码 0：`status=already-patched`（幂等零写入）。
6. `agcn uninstall --json` → 退出码 0：`status=restored`、`sha256=8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；数据目录仅余 `logs/patch.log`（备份与清单已按预期清理）。
7. 全量对比：沙箱安装目录卸载后与安装前 458 个文件逐文件 SHA-256 完全一致（`SANDBOX_FULL_RESTORE_IDENTICAL`）；真实安装目录前后 458 个文件哈希完全一致（`REAL_INSTALL_UNCHANGED`）；真实 `%USERPROFILE%\.gemini` 前后 28,485 个文件哈希完全一致（`REAL_GEMINI_UNCHANGED`）。

**结论**：T-SAFE-05 由「部分」更新为**已验证**——全流程（full 安装 → 状态 → 幂等 → 卸载还原）在隔离副本中逐字节还原，真实安装目录与真实用户数据目录全量哈希零改动；沙箱目录与临时清单验证后已删除。仍未验证的仅剩需登录态/桌面交互的边界与真实 NSIS 自动更新流程（见 §2 状态表与 `docs/TASKS.md` T-M4-01）。

### 2.10 官方词条真实语料核对与进程检测超时复验（2027-01-01，2.0.4）

**目的**：① 为 T-LOC-06（`agcn check-official`）补上此前只有合成夹具的**真实官方语料**验证，并为 T-M5-01 提供 2.43.1 的维护基线结论；② 排查本轮沙箱操作中 `agcn install` 长时间无输出的现象。

**环境与隔离**：Antigravity 2.43.1（真实安装目录 `%LOCALAPPDATA%\Programs\antigravity`，`app.asar` 8,688,903 B / SHA-256 `8f9bc53c…7703d2`，全程未改动）；真实安装目录 `robocopy /E /COPY:DAT` 复制到 `.tmp/acc/app`（458 文件 / 653.4 MB）；沙箱应用以独立 `USERPROFILE`/`HOME`/`APPDATA`/`LOCALAPPDATA`/`TEMP` + `--user-data-dir=.tmp/acc/profile` 启动，未登录、未加载真实 profile。

**官方语料获取（只读）**：真实 asar 内不含 `i18n` 资源，官方词条由应用本地服务在运行时提供。沙箱应用启动后 `main.log` 记录 `Host bridge server listening on http://127.0.0.1:<port>`，据此以 `Invoke-WebRequest` 取 `http://127.0.0.1:<port>/i18n/en.json` 与 `/i18n/zh-CN.json`：`en.json` 596,343 B、`zh-CN.json` 779,693 B，两者均 **7,577 键**（`message` + `placeholders` 结构）。语料仅落 `.tmp/`、只做只读比对，**未入库、未分发、未拼进补丁**，验证后随沙箱删除。

**T-LOC-06 真实数据结果**（`agcn check-official --official-en … --official-zh … --json`，退出码 0）：

- `checkedEntries=44`、`checkedIds=89`、`enKeys=7,577`、`zhKeys=7,577`。
- `affectedEntries=[]`：`whitelist.officialCovered` 的 44 个覆盖项、89 个消息 ID 在真实 2.43.1 语料中**全部存在且官方英文未变**（无 `missing-key`/`missing-en`/`missing-zh`/`en-changed`）。
- `newlyCovered=["Delete"]`：官方英文已出现同名词条。核对后**判定保留**在 `renderer-extra.json`——本词库该条目的源值为 `Delete `（带尾随空格），官方语料中不存在该形态（全库仅 2 条尾空格消息，均非此词），其汉化依赖渲染层按 trim 匹配；迁入 `officialCovered` 会让尾空格场景失去兜底、回退英文，故**不改词库**，判定写入 `CHANGELOG.md [Unreleased]` 与 `docs/TASKS.md` T-M5-01。
- 附带观察：沙箱实例自动更新检查回报 `Update for version 2.43.1 is not available (latest version: 2.43.1)`，即当前无高于 2.43.1 的正式版可跟随。

**进程检测卡死与超时复验**：本轮沙箱 `agcn install --mode full` 长时间无输出。定位：`agcn` 子进程 `tasklist.exe /NH /FO CSV` 卡住不退出（本机直接执行同一命令 20 秒仍未结束；带 `/FI` 过滤参数的查询秒级返回），旧实现 `Command::output()` 无限等待。修复（`src/process_check.rs`，详见 `CHANGELOG.md [Unreleased] Fixed`）：进程检测改为按镜像名逐个过滤查询（`/FI "IMAGENAME eq antigravity.exe"` / `language_server.exe`），输出由独立线程读取、主线程按 15 秒超时轮询。实机复验：

- 修复前（全量枚举）：`agcn install` 挂起 >5 分钟无输出（手工终止）。
- 中间态（仅加超时、仍全量枚举）：同一沙箱 **18,137 ms 中止**，退出码 `13`，JSON 错误含「进程检测超时：tasklist.exe 在 15 秒内未返回…已中止本次操作」，`reason: tasklist-timeout`；沙箱 `resources\app.asar` 仍为 `8f9bc53c…7703d2`（**零写入**）。
- 修复后（过滤查询 + 超时兜底）：同一沙箱完整生命周期**复跑通过**——`diagnose` 0（11.7 s）、`install --mode full` 0（19.9 s，`status=patched`、`appVersion=2.43.1`、`patchedSha256=8c68e8f5…abe4dc`、`backupSha256` 与原始一致）、`status` 0（`currentSha256` 等于 `patchedSha256`）、重复 `install` 0（`already-patched`，2.0 s 零写入）、`uninstall` 0（11.2 s，`restored`，沙箱 `app.asar` 回到 `8f9bc53c…7703d2`）、再次 `uninstall` 退出码 14（未检测到补丁清单）；数据目录仅余 `logs/patch.log`（472 B）。
- 结论：本机 `tasklist` 全量枚举卡死不再是安装链路的阻塞点，超时分支亦保留为兜底（宁可拒绝写入）；§2.9 的 T-SAFE-05 结论不受影响，本轮未重复全量哈希对比。

**清理与真实目录核对**：`RESIDUAL_PROCS=0`；`.tmp/acc/`（沙箱、profile、官方语料、临时脚本）整目录删除；真实安装目录 `app.asar` 仍为 8,688,903 B / `8f9bc53c…7703d2`，真实 `%USERPROFILE%\.gemini` mtime 仍为 `2026-08-12T15:38:59.0727954Z`（未变）。

### 2.11 官方新版本跟随检查（2027-01-01，轻量通道）

沙箱起应用看自动更新回报是终局证据，但每次要复制 653 MB 安装目录。为让 T-M5-01 的日常巡检可低成本执行，新增只读脚本 `scripts/check-official-version.mjs`：读 `manifests/baseline-*.json` 的 `appVersion` 作为适配基线，抓官方下载页的桌面版下载链接（`/antigravity-hub/<版本>-<构建号>/windows-x64/`）解析出官方最新版（旧页面的 `data-hub-latest-version` 徽章解析保留为兼容分支），两者比对后按状态退出（`0` 一致 / `1` 有新版 / `2` 查询失败），不写任何文件、不联网上传。

本机实测（2027-01-01）：

```
$ node scripts/check-official-version.mjs
官方最新版 v2.43.1 与适配基线 antigravity-2.43.1-win32-x64 一致（v2.43.1），无需跟随。（exit 0）

$ node scripts/check-official-version.mjs --json
{ "baselineId": "antigravity-2.43.1-win32-x64", "baselineVersion": "2.43.1",
  "latestVersion": "2.43.1", "status": "up-to-date",
  "source": "https://antigravity.google/download", "error": null }（exit 0）
```

`--url` 可换语言页（`?hl=zh-cn` 实测同一结果）。新版本出现时脚本按 `exit 1` 打印三步跟随流程（取沙箱语料 → `check-official` 核对漂移 → 新增 `baseline-<ver>.json` 并重跑门禁）。

**离线可测（2027-01-02 补充）**：脚本增加 `--selftest`（内嵌 6 个解析用例：徽章 / 下载链接取版本 / 优先 windows-x64 / 不误取 IDE 版本 / 徽章带空白 / 无版本号，全通过才 `exit 0`）与 `--html <file>`（从本地页面解析，不发网络请求），因此解析逻辑可在无网环境验证；CI 只跑 `node --check` + `--selftest`，**不跑联网查询**——GitHub Actions 侧访问官方站点会引入网络抖动与外部依赖，真实巡检仍由维护者本地执行。本机实测：

```
$ node scripts/check-official-version.mjs --selftest
自检通过：6 个解析用例（徽章 / 下载链接 / windows 优先 / 不误取 IDE / 无版本）（exit 0）

$ node scripts/check-official-version.mjs --html .tmp/fixture.html   # 夹具含 v2.99.0
发现官方新版本 v2.99.0（基线 v2.43.1）：…（exit 1）

$ node scripts/check-official-version.mjs --html .tmp/missing.html
官方版本查询失败：ENOENT …（来源 .tmp/missing.html）（exit 2）
```

同时确认：真实 asar 内不含 `i18n` 资源（1,204 个条目中无 `i18n`/`zh-CN` 相关文件），官方语料只能在应用运行时从本地 host bridge 取得，故 §2.10 的取语料流程仍是新版本跟随的必要步骤。

## 3. 测试分层

| 层级 | 范围 | 方法 | 载体 |
| --- | --- | --- | --- |
| L1 词库静态校验 | 补充词库条目、术语、白名单 | `src/locale_validate.rs`（`agcn validate`） | `tests/locale_validation.rs` |
| L2 单元/静态契约 | 运行时脚本结构、钩子符号、词典译文、清单校验、asar 边界、原子写入、日志脱敏、JS 结构配对 | Rust 纯函数 + `src/js_sanity.rs` | `tests/core_hardening.rs`、`tests/runtime_contract.rs`、`tests/runtime_static.rs`、`tests/main_literals.rs`、`tests/maintenance_scripts.rs` |
| L3 生命周期集成 | 安装/幂等/重打/不兼容/卸载/占用中止/备份校验/回滚/模式切换 | `.tmp` 沙箱副本 + 合成 asar 夹具，注入空进程检测与写入闭包 | `tests/cli_lifecycle.rs`、`tests/cli_hardening.rs`、`tests/cli_rollback.rs`、`tests/cli_rollback_resilience.rs`、`tests/full_build.rs` |
| L4 工具链端到端 | `--version/--help/validate/check-version/build-patch/audit-boundaries/review-lexicon`、落地页静态资源与安全头 | 编译产物子进程 + 文件系统断言 | `tests/tool_commands.rs`、`tests/lexicon_tools.rs`、`tests/landing.rs` |
| L5 沙箱端到端（真实应用） | 官方中文启用、页面文案、菜单树、降级 | 完整复制安装目录 + 隔离 profile 启动沙箱 `Antigravity.exe` + CDP 断言 | 手工/临时脚本（历史证据 §2.1～§2.3、§2.7、§2.8；未纳入 CI） |
| L6 手工验收 | 对话框、托盘、更新提示、向导、远程断连、SSH 问答、设备授权、计算机使用、guest 提示 | 按 §6.6 逐项触发并记录截图/结果 | 待执行（T-M4-01） |
| L7 性能与安全 | 启动耗时增量、安装耗时、无外部请求、日志脱敏、注入失败降级 | 计时对比、网络抓包/日志检查、故障注入 | 历史实测 §2.4、§2.7、§2.8 + Rust 日志脱敏断言 |

## 4. 测试环境与数据准备

### 4.1 环境要求

- Windows 10/11 x64；基线 Antigravity `2.43.1`（Electron `44.9.1`）；
- 自动化测试不依赖真实应用：`cargo test --offline` 使用 `src/fixtures.rs` 合成 asar 夹具与 `.tmp/<前缀>-<pid>-<nanos>-<seq>` 沙箱目录（`tests/common/mod.rs` 的 `Sandbox`，Drop 自动删除）；
- 真实应用沙箱：在 `.tmp/` 下（空间不足时可临时改放系统临时目录独立目录并在当轮整目录删除）完整复制安装目录，禁止在真实 `%LOCALAPPDATA%\Programs\antigravity` 上执行写操作测试；
- 沙箱使用独立 profile，**必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`**，否则应用语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`（M4 已踩坑，见 §2.1）；
- 记录真实安装目录关键文件（`app.asar` 等）的 SHA-256，测试结束复核未变化；测试完毕清理 `.tmp/`。

### 4.2 测试样本（合成夹具）

| 样本 | 构造方式 | 用途 |
| --- | --- | --- |
| 基线原版 | `fixtures::make_default_asar("2.43.1")`（含 `dist/main.js` 两处锚点、`preload.js`、通知/托盘字面量文件） | 安装、幂等、卸载还原比对 |
| 补丁后版本 | 工具生成的补丁 `app.asar` | 幂等、卸载前置条件 |
| 模拟更新版 | 合成新版原版 `app.asar` | 更新后重打 / `app-updated` 清理 |
| 不兼容版 | 版本号 3.0.0 或删除 `setupApplicationMenu` 锚点 / 缺壳层锚点 | 安全拒绝零写入 |
| 异常场景 | 篡改备份/补丁哈希（写入闭包注入）、损坏清单、进程占用 | 失败回滚、降级与中止提示 |

> 合成夹具仅用于测试，不包含 Antigravity 官方文件或官方词条；真实应用文件属第三方软件，不得提交进仓库。

## 5. 测试矩阵

| 维度 | 取值 |
| --- | --- |
| 系统显示语言 | `zh-CN`（自动中文）、`en-US`（默认英文，可手动切中文） |
| 应用状态 | 首次启动/已登录、已有旧 `app_storage.json`、应用运行中/未运行、自动更新前后 |
| 安装模式 | `minimal`（官方中文 + 渲染层 DOM 翻译）、`full`（增加主进程壳与主进程词条/字面量） |
| 安装路径 | 默认 `%LOCALAPPDATA%\Programs\antigravity`、自定义路径（`--install-dir`） |
| 语言操作 | 跟随系统、手动选 zh-CN、切回 English、选系统默认、自动横幅「还原/关闭」 |

## 6. 核心用例清单

状态标记：`已验证`（自动化测试覆盖或真实应用实测）、`部分`（部分覆盖/待人工边界）、`待实现`/`待执行`。

### 6.1 词库静态校验（L1）

| 用例 | 校验内容 | 状态 |
| --- | --- | --- |
| T-LOC-01 | 键唯一且非空；必填字段（键、英文原文、中文译文、模块/位置、审校状态）齐全 | 已验证（`tests/locale_validation.rs`、`src/locale_validate.rs`） |
| T-LOC-02 | 译文非空；除白名单外译文不得与英文完全相同 | 已验证（`tests/locale_validation.rs`） |
| T-LOC-03 | 占位符/变量集合（`{name}`、`{count}`、`$1`、`$NAME$` 等）与英文一致 | 已验证（`tests/locale_validation.rs`） |
| T-LOC-04 | 无非法控制字符、无整句未翻译残留、HTML 标签/快捷键文本一致 | 已验证（`tests/locale_validation.rs`） |
| T-LOC-05 | 覆盖官方词条的条目必须写明原因；术语与 `docs/glossary.md`/官方词条一致 | 已验证（`tests/locale_validation.rs`） |
| T-LOC-06 | 官方 `zh-CN.json` / `en.json` 键变化检测：按 `whitelist.officialCovered` 的 `officialIds` 检测 `missing-key` / `missing-en` / `missing-zh` / `en-changed` 并报告受影响项，同时提示已被新版官方英文覆盖、可迁入 `officialCovered` 的 `renderer-extra` 条目 | 已验证（`tests/official_check.rs` 4 用例 + `agcn check-official --official-en/--official-zh`，只读、不打包官方词条；2026-12-29，2.0.3）；2027-01-01 追加真实语料核对（真实 2.43.1 官方 en/zh-CN 各 7,577 键，44 项 / 89 个消息 ID 无变化，见 §2.10） |

### 6.2 补丁生命周期（L3）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-PAT-01 | 全新安装：备份生成、清单写入、补丁后哈希 `patchedSha256` 与清单一致、`package.json` 版本保持 2.43.1 | 已验证（`tests/cli_lifecycle.rs`、`tests/full_build.rs`；历史真实沙箱 §2.1～§2.3） |
| T-PAT-02 | 幂等安装：再次安装返回 `already-patched`，文件与备份无变化 | 已验证（`tests/cli_lifecycle.rs`、`tests/full_build.rs`） |
| T-PAT-03 | 更新后重打：模拟新版原版替换后安装，返回 `repatch-after-update`，备份刷新为新原版并重打成功 | 已验证（`tests/cli_lifecycle.rs`、`tests/full_build.rs`、PoC） |
| T-PAT-04 | 不兼容拒绝：3.0.0 或锚点缺失，返回 `incompatible`，原文件哈希不变（零写入），备份保留 | 已验证（`tests/cli_lifecycle.rs`、`tests/full_build.rs`） |
| T-PAT-05 | 卸载还原：还原后与备份逐字节一致（SHA-256 对齐） | 已验证（`tests/cli_lifecycle.rs`、`tests/full_build.rs`） |
| T-PAT-06 | 卸载保护：应用已更新替换（当前哈希 ≠ `patchedSha256`）时仅清理过期清单/备份，不覆盖新版文件 | 已验证（`tests/cli_lifecycle.rs`、`tests/cli_hardening.rs`） |
| T-PAT-07 | 进程占用：Antigravity 运行中安装/卸载明确中止，不改文件、不强杀进程 | 已验证（`src/process_check.rs` fail-closed + 历史真实运行中沙箱退出码 11） |
| T-PAT-08 | 失败回滚：临时写入/重命名失败或备份哈希不符时自动回滚，无半补丁状态 | 已验证（`tests/cli_rollback.rs`，退出码 12、无残留） |
| T-PAT-09 | 配置键回滚：不误删用户原有 `app_storage.json` 键；仅回滚工具引入的键 | 已验证（`tests/cli_rollback.rs`：安装/卸载后隔离 `APPDATA` 文件字节不变，`configKeysChanged: []`） |

### 6.3 官方 zh-CN 启用（L4）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-I18N-01 | zh-CN 系统启动后 `html lang="zh-CN"`，主界面/设置页中文，`chrome.i18n.getMessage` 返回中文 | 已验证（历史真实页面 §2.1/§2.3 + `tests/runtime_static.rs` 静态契约） |
| T-I18N-02 | 设置 → 外观 → 语言（`appearance-language`）可见，显示简体中文并可切换 | 部分（PoC；隔离 profile 未登录未进入设置页） |
| T-I18N-03 | 手动选 English 后界面恢复英文；选系统默认按系统语言解析；`agy.locale` 按预期写入/删除 | 待执行 |
| T-I18N-04 | 自动切换横幅显示中文，关闭/还原行为正常，`agy.i18n.autoLocaleBannerDismissed` 生效 | 待执行（横幅已观察到，交互待验） |
| T-I18N-05 | 仅注入 `enable-i18n`：不出现开发者设置页/环境信息等副作用 | 已验证（静态契约 `tests/runtime_static.rs`：仅 `enable-i18n`，仅回环地址注入） |

### 6.4 主进程菜单（L2/L4）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-MENU-01 | 菜单树回读：`File/Edit/View/Window` → `文件/编辑/视图/窗口`，所有可见子项中文 | 已验证（历史真实应用菜单树 §2.3 + `tests/runtime_static.rs` 符号/词库契约） |
| T-MENU-02 | role 型菜单项（quit/minimize/zoom/close/togglefullscreen 等）行为保留，accelerator 不变 | 已验证（历史真实菜单树 role/accelerator 保留 §2.3；真实点击触发未执行） |
| T-MENU-03 | 异步追加项（如 WSL 菜单）完成后同样被翻译，无中英混杂残留 | 部分（Node 版合成测试已验证；真实应用 WSL 菜单未触发，本机安全策略阻止 `wsl.exe`） |
| T-MENU-04 | 主进程菜单重建异常时保留官方菜单，应用正常启动 | 已验证（§2.8：`v4-menu-fault.asar` 真实应用沙箱，`patchMenu`/`patchTray`/`applyApplicationMenu` 均抛错 → 官方英文菜单与 role/accelerator 完整保留、无异常无白屏，`dialog.*` 包装不受影响） |

### 6.5 渲染层 DOM 翻译层（L3/L4）

| 用例 | 场景与期望 | 状态 |
| --- | --- | --- |
| T-DOM-01 | 文本节点替换：`Provide Feedback` → `提供反馈` | 已验证（历史真实页面 `Archive Workspace`→`归档工作区` + `tests/runtime_static.rs` 词典断言） |
| T-DOM-02 | 属性替换：`placeholder`/`title`/`aria-label`/`alt` | 已验证（历史真实页面 + `tests/runtime_static.rs` 属性契约） |
| T-DOM-03 | 首尾空白保留 | 已验证（历史真实页面 `"  Render failed  "` + `tests/runtime_contract.rs`） |
| T-DOM-04 | 跳过规则：`SCRIPT/STYLE/NOSCRIPT/TEXTAREA/CODE/PRE`、`contenteditable="true"`、`[data-agy-i18n-skip]` 不替换 | 已验证（历史真实页面 + `tests/runtime_static.rs` 跳过标签与标记断言） |
| T-DOM-05 | 动态渲染：React 后续渲染与提示条被 `MutationObserver` 覆盖；聊天区/输入区/代码块用户内容不被误译 | 部分：引导页运行时段 19/19 通过（§2.7）；聊天区/已登录主界面仍待登录态抽样 |
| T-DOM-06 | 模板/插值句规则准确匹配，不出现误替换或残留占位符 | 部分：已修复 `Open {appName}` 误伤并保留静态断言；真实引导页模板/路径/品牌不误译（19/19）；聊天区待登录态抽样 |

### 6.6 主进程壳与辅助页面（L5；`full` 模式已实现）

`minimal` 模式不改主进程壳；`full` 模式已由合成夹具与历史真实 asar 副本/隔离应用验证（§2.2～§2.3），以下真实应用交互验收待 T-M4-01 执行：

| 用例 | 覆盖范围 | 状态 |
| --- | --- | --- |
| T-SHELL-01 | 退出确认对话框（标题/正文/按钮/默认按钮/取消语义） | 静态/合成阶段已验证（Node 版时期）；真实应用待执行 |
| T-SHELL-02 | 更新相关菜单与对话框（检查更新/下载/重启更新/无更新/失败提示） | 静态/合成阶段已验证；真实应用待执行 |
| T-SHELL-03 | 启动错误框（Binary not found / Startup failed / WSL setup failed）与 WSL 提示 | 静态/合成阶段已验证；真实应用待执行 |
| T-SHELL-04 | 托盘菜单与提示（数量单复数处理、确认/权限提示、停止/审核操作、状态不变） | 部分：字面量替换（`tests/main_literals.rs`）与历史真实应用验证；真实通知/菜单待执行 |
| T-SHELL-05 | 辅助页面：IDE 安装向导、启动预配/加载遮罩、远程断连页、`<html lang="zh-CN">` 与布局拖拽行为 | 部分：历史真实加载遮罩与主进程辅助页已验证（§2.3）；远程断连页/完整向导交互未触发 |
| T-SHELL-06 | SSH/远程主机问答、设备连接授权、guest 对话框：标题/标签/按钮/错误中文，字段类型与提交逻辑不变 | 待执行 |
| T-SHELL-07 | 计算机使用权限引导与浮层：流程不变，产品名/设备名/路径原样保留 | 待执行 |

### 6.7 性能与安全（L6）

| 用例 | 指标或期望 | 状态 |
| --- | --- | --- |
| T-PERF-01 | 补丁安装/卸载耗时 ≤30 秒（普通 SSD） | 已验证（历史沙箱安装 926 ms、卸载约 2 秒；Rust 版 `build-patch` 合成夹具生命周期毫秒级） |
| T-PERF-02 | 相对原版启动时间增量 ≤1 秒；常驻内存增量可忽略；安装体积无显著增大（备份除外） | 已验证（条件通过，§2.4）；常驻内存增量未单独计量 |
| T-SAFE-01 | 注入脚本失效时应用仍以英文正常启动，无白屏/崩溃 | 已验证（§2.7 故障注入） |
| T-SAFE-02 | 注入不发起外部网络请求，不修改 Cookie/Token/认证数据 | 已验证（§2.7 抓包 + 静态审计） |
| T-SAFE-03 | 工具日志不包含账号/Cookie/Token 等敏感信息 | 已验证（`tests/core_hardening.rs` 脱敏断言） |
| T-SAFE-04 | 词库请求失败回退官方 `en`，不白屏 | 已验证（§2.7 变体通过；§2.8 真实 `zh-CN.json` 拦截 → 自动回退官方 `en.json`，页面英文无白屏、主进程菜单仍中文） |
| T-SAFE-05 | 全流程无用户会话/项目数据改动 | 已验证（§2.9 全量哈希对比：沙箱 458 文件卸载前后逐字节一致；真实安装目录 458 文件与真实 `.gemini` 28,485 文件前后 SHA-256 完全一致） |

## 7. 验收标准

指标与功能验收清单以 `docs/requirements.md` §7.1～§7.2 为准（官方词条完整率、占位符一致性、备份还原校验、启动性能增量、安装/卸载耗时等）；本文 §6 记录各用例的验证状态。

## 8. 测试执行与记录

1. 执行前记录：测试日期、环境（OS/应用版本）、工具版本（`agcn --version`）、用例编号或测试文件。
2. 每个用例记录：输入/步骤、期望、实际结果、证据（命令输出摘要/哈希/CDP 断言/截图）、结论（通过/失败/阻塞）。
3. 哈希一律记录完整或可对比的前后缀；沙箱验证前后都记录真实安装目录哈希。
4. 失败用例保留最小复现步骤与日志摘要；**不得修改预期来掩盖失败**。
5. 测试结束清理 `.tmp/` 中本轮临时文件；需要保留的证据转为文档摘要或测试断言。
6. 测试通过后按 `docs/development.md` §10 更新 CHANGELOG 与相关文档状态。

## 9. 缺陷分级与反馈

| 级别 | 定义 | 示例 |
| --- | --- | --- |
| Blocker | 导致应用无法启动/白屏、数据损坏、无法还原 | 注入异常致启动崩溃；还原后哈希不一致 |
| Critical | 核心功能破坏或安全问题 | 登录/会话异常；修改用户原有配置；误写新版原版文件 |
| Major | 主要界面汉化缺失或关键流程错误 | 菜单仍大段英文；对话框按钮语义错误；不兼容版本被误写 |
| Minor | 局部文案/体验问题 | 个别词条未译、术语不统一、截断错位 |

反馈缺陷时请附 `docs/usage.md` §5.2 所列信息，禁止包含敏感数据。

## 10. CI 配置

- 运行环境：GitHub Actions `windows-latest`（Rust stable），工作流 `.github/workflows/ci.yml`；触发为 `push` / `pull_request` 到 `main` / `develop`（`permissions: contents: read`、按分支取消过期运行、20 分钟超时）。
- 门禁步骤：`actions/checkout`（固定 SHA）→ `dtolnay/rust-toolchain`（固定 SHA，显式 `toolchain: stable`，含 `rustfmt`/`clippy`）→ `cargo fmt --all -- --check` 与 `cargo clippy --locked --all-targets -- -D warnings` → `cargo test --locked`（18 个测试套件 / 0 失败，含 `agcn validate`/`check-version`/`audit-boundaries`/`build-patch`/`check-official` 端到端）→ 维护脚本离线自检（`node --check scripts/check-official-version.mjs`、`node --check scripts/pre-release.mjs`、`--selftest`，均不联网）→ `cargo run --locked -- --version` → `cargo run --locked -- build-patch` → **发布前核对**（`node scripts/pre-release.mjs` 18 项只读核对，见 §10.1）→ `actions/upload-artifact`（固定 SHA）上传源码 zip 与 `dist/build-report.json`。
- 版本一致性：`src/check_version.rs`（`agcn check-version`）以 `VERSION` 与 `Cargo.toml` 为基准，核对 README 徽章/当前状态标题、`CHANGELOG.md` 对应版本小节、关键文档版本示例与两项工作流关键步骤。
- 发布前核对含 tag 一致性一项：`scripts/pre-release.mjs` 用内置 `zlib` 解压 `.git` 松散对象，判断 `v<VERSION>` 是否已存在、指向哪个提交（不执行 `git` 命令），已存在时提示「同版本不可重发」。
- 供应链加固：两项工作流中所有 `uses:` 均固定到 40 位提交 SHA（不再使用 `@v4`/`@stable`/`@v2` 浮动引用），`tests/maintenance_scripts.rs` 的 `workflows_pin_every_action_to_a_commit_sha` 静态守门；因 `dtolnay/rust-toolchain` 以 `toolchain` 输入（而非 ref 名）决定工具链，固定 SHA 后必须显式写 `toolchain: stable`。
- 补丁构建门禁：`agcn build-patch`（`src/build_patch.rs`）以 `src/fixtures.rs` 合成夹具验证 `minimal`/`full` 构建与生命周期，输出 `dist/build-report.json` 与 `dist/antigravity-cn-v<版本>-source.zip`；报告标注 `fixtureOnly: true`，产物不含 Antigravity 官方文件，写入 `dist/` 并 gitignore。
- 标签发布：`.github/workflows/release.yml` 在 `push tag v*` 时校验标签与 `VERSION` 一致、运行 `cargo test --locked` 与 `build-patch`、`cargo build --release --locked` 编译 `agcn.exe`，通过 `softprops/action-gh-release`（固定 SHA）上传源码 zip、构建报告与 `dist/agcn-v<版本>-windows-x64.exe`。
- 需要真实应用的沙箱端到端与手工验收（T-I18N/T-MENU/T-DOM 真实页面/T-SHELL/故障注入等）不在 CI 执行，由 T-M4-01 跟踪并记录在本文。

### 10.1 发布前核对脚本（2027-01-02）

`scripts/pre-release.mjs` 是只读核对器：不创建 tag、不推送、不发布，只把「能不能发」的机械项一次性查完。18 项分六组——版本一致性（`VERSION` vs `Cargo.toml`、`Cargo.lock`）、变更记录（`CHANGELOG` 有 `[<版本>]` 小节且保留 `[Unreleased]`）、README（徽章 `badge/version-<版本>-` 与当前状态标题）、发布产物（`dist/agcn-v<版本>-windows-x64.exe`、`dist/antigravity-cn-v<版本>-source.zip`、`build-report.json` 的 `toolVersion` 与 `fixtureOnly`）、文档（`docs/install-deploy.md` 的 `"toolVersion"`、`docs/usage.md` 版本、`docs/STATE.md`/`docs/TASKS.md` 存在）、源码包漂移（`scripts/source-zip-drift.mjs`：zip 中央目录条目集合与未压缩大小必须与 `build_patch_source.rs` 打包规则在磁盘上的现状一致）。支持 `--json` 输出，退出码 `0` 全通过 / `1` 有 FAIL / `2` 无法核对。

本机实测（2027-01-02）：

```
$ node scripts/pre-release.mjs
[版本一致性] … [文档]
核对通过：18 项（v2.0.5）。发布动作仍需人工确认：
  git tag -a v2.0.5 -m "v2.0.5" && git push origin v2.0.5
  （tag push 会触发 release.yml 自动构建并公开发布 GitHub Release，不可撤回）（exit 0）

# 负例：把 VERSION 改成 9.9.9
核对失败：12 / 18 项未通过（exit 1）
```

该脚本同时是 CI 门禁的一步（`build-patch` 之后、上传产物之前执行），CI 里带 `--ci`：CI 只跑 `cargo run -- build-patch`、不构建 release 二进制，故「发布二进制存在」一项标为 `SKIP`，其余 16 项照常核对（`核对通过：16 项，1 项跳过`）。本地发布前应不带 `--ci` 跑一次，确保 `dist/agcn-v<版本>-windows-x64.exe` 也在位。CI 里它验证的是「版本、变更记录、文档、构建报告彼此自洽」；**打 tag 与发 Release 仍需人工决定**，脚本只打印命令并显式标注不可撤回。
