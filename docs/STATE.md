# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v5.3 |
| 日期 | 2026-12-29 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |

## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`2.0.2`**（Rust 重构版 + 审查修复与模块拆分 + 沙箱复验证据回填的发布版；`VERSION`、`Cargo.toml`、`Cargo.lock` 已同步）。M0～M4 核心完成（M2 词条仍为 `ai-reviewed`，人工终审 T-M2-01 待用户抽查确认）；版本历史与各版本修复见 `CHANGELOG.md`，测试证据见 `docs/testing.md`。
- 本轮（2026-12-29，2.0.1 → 2.0.2）：发布轮——把 `docs/testing.md` §2.8 的 T-MENU-04 / T-SAFE-04 真实应用沙箱复验证据随版本号一并发布；同步 `VERSION`、`Cargo.toml`、`Cargo.lock`、README 徽章与当前状态标题、`CHANGELOG.md`（`[Unreleased]` 归档为 `[2.0.2]`）、`docs/*.md`、`.github/` 模板与落地页到 `2.0.2`；`cargo build --release --locked --offline` 重建二进制并产出 `dist/agcn-v2.0.2-windows-x64.exe`、`dist/antigravity-cn-v2.0.2-source.zip` 与 `dist/build-report.json`（旧 `2.0.1` 产物已移除）；本轮**无产品源码变更**，实测见 §4.2。
- 2.0.1 轮（2026-12-29，2.0.0 → 2.0.1）：全面审查并修复——`diagnose` 在未安装原版 `app.asar` 上误报 `anchorsOk=false`（改为 `webFrame` 锚点判定，已安装时再要求补丁标记，并补回归测试）；安装回滚默认删除函数不再吞错；`zip` deflate 失败退回 stored 并同步方法号；按单文件 ≤200 行规范拆出 20 余个子模块（`cli_*`、`locale_validate_*`、`audit_*`、`build_patch_*`、`inject_*`、`install_*`、`review_lexicon_*`、`manifest_validate`、`js_sanity_scan`），公开 API 路径保持不变；版本与文档/落地页/CHANGELOG 同步。
- 停点：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline --locked` 全绿（13 个集成测试文件 / 62 用例）；`agcn check-version`（v2.0.2）、`agcn validate`、`agcn audit-boundaries`、`agcn build-patch` 通过；release 二进制 `dist/agcn-v2.0.2-windows-x64.exe`、源码包 `dist/antigravity-cn-v2.0.2-source.zip` 与 `dist/build-report.json` 已重建（真实 `app.asar` 隔离副本上的 `minimal`/`full` 安装、幂等、模式切换拒绝、卸载逐字节还原为 2.0.1 轮次实测，本轮未改产品源码、未重跑沙箱）。2.0.2 改动已提交 `main` 并打 `v2.0.2` 标签，推送经本机代理执行（§4.2）。
- 2.0.1 轮补测（2026-12-29，QA 复核并回填 `docs/testing.md` §2.8）：用 Rust 版 `agcn` 在真实应用沙箱完成两项此前标「部分」的边界——**T-MENU-04 已验证**（`v4-menu-fault.asar`：`dist/agy-i18n-main-menu.js` 7,261 B 同尺寸替换为 `patchMenu`/`patchTray`/`applyApplicationMenu` 均抛错的故障模块，三钩子命中计数各 1；官方英文菜单与 role/accelerator 完整保留、`dialog.*` 包装仍 true、异常 0、无白屏，`stableAtMs=9,370 ms`）与 **T-SAFE-04 已验证**（CDP `Fetch` 拦截 `i18n/zh-CN.json?v=ab5ba791` → `net::ERR_FAILED` 后应用自动请求 `en.json` → HTTP 200，页面 `lang=en`、中文 0 字、无白屏，主进程菜单仍为中文，`stableAtMs=9,214 ms`）。两场景请求主机仅本机回环与 `fonts.googleapis.com`/`fonts.gstatic.com`，Cookie 0、`localStorage` 仅官方 `agy_session_csrf_token`。QA 独立复跑的门禁与真实安装目录三文件哈希、`.gemini` mtime 均一致；清理后残留进程 0、`.tmp` 已删。剩余人工边界（已登录 profile 设置页/横幅、真实系统对话框、托盘点击/通知、SSH/远程/设备授权/计算机使用问答、WSL 菜单项、聊天区 DOM、T-SAFE-05 全量哈希）保留在 `docs/TASKS.md` T-M4-01，不宣称全部手工验收通过。
- 环境限制：本机安全策略拦截应用启动 `wsl.exe`（`main.log` `spawn EPERM` / `PROGRAM BLOCKED BY SECURITY POLICY`），WSL 菜单项（T-MENU-03）仍不可验。

## 2. 下一步

按 `docs/TASKS.md` 推进：用户抽查词库对照表后完成 T-M2-01 改标 `reviewed`（`agcn review-lexicon --out <文件>`）；剩余人工边界验收（T-M4-01，需登录态或桌面交互）；T-M5-01 持续维护。开始前先实查 `git status`、`git log`、`VERSION`/`Cargo.toml` 并跑 `cargo test --offline` 确认基线。

## 3. 已知坑与约束

- **验收基线**：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（13 个集成测试文件 / 62 用例，其中 `tests/tool_commands.rs` 以子进程方式端到端验证 `--version/--help/validate/check-version/build-patch`）、`cargo run --offline --locked -- build-patch`；CI 为 `.github/workflows/ci.yml`（`windows-latest` / Rust stable，运行 `cargo fmt`/`cargo clippy`/`cargo test --locked`/`cargo run --locked -- build-patch`）。
- **版本一致性门禁**：`src/check_version.rs`（`agcn check-version`）校验 `VERSION` 与 `Cargo.toml`、README 徽章与当前状态标题、`CHANGELOG.md` 版本小节、`docs/install-deploy.md` 的 `"toolVersion"` 与 `查看工具版本（<x>）`、`docs/usage.md` `（当前 \`<x>\`）`、`docs/architecture.md` `"toolVersion"` 及两项工作流关键步骤。
- **模块拆分约定**：源码单文件 ≤200 行（`src/*.rs` 已全部满足）；拆分模块以 `pub use` 重导出保持原公开路径（如 `install::{MINIMAL_FILES, FULL_FILES}`、`locale_validate::{check_dictionary, check_glossary, check_whitelist, validate_locale_dir}`、`inject_build::{build_patched_asar, build_main_shell_script, inject_main_shell}`）。
- **回滚用例注入点**：`src/install.rs` 的 `InstallDeps` 支持注入 `atomic_write` / `remove_if_exists` / `list_processes`（仅库 API，不增加 CLI 绕过开关）；`tests/cli_rollback.rs` 与 `tests/cli_rollback_resilience.rs` 覆盖 T-PAT-08/09；默认删除函数删除失败会返回错误（仅 `NotFound` 视为成功）。
- **本地构建链接器**：本机 Git Bash 的 `link.exe` 是 GNU coreutils，不能用于 Rust 链接；需在 PowerShell 中把 `LIB` 指向 MSVC `VC\Tools\MSVC\14.44.35207\lib\x64` 与应急导入库 `E:\Github\rust-fancyzones\.tmp\msvc-lib`（可从 `E:\Github\rust-fancyzones\.tmp\msvc-lib` 复制或由其 `scripts/prepare-msvc-libs.ps1` 生成），并把 `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\14.44.35207\bin\Hostx64\x64` 加入 `PATH`；`.tmp` 清理后需重建。本机实测存在版本为 `14.44.35207`（早期记录的 `14.52.37025` 在本机不存在，按实测校准）；CI（带 Windows SDK）无此问题。
- **真实基线实测（2.43.1）**：真实 `app.asar` 8,688,903 B，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`Antigravity.exe` `ecaae62e…c5bca2cf`；`resources\bin\language_server.exe` `4983d9bd…7b58152674`；真实 `.gemini` mtime `2026-08-12T15:38:59.0727954Z`。
- **full 模式注入**：`dist/main.js` 两处唯一锚点注入 `install()` / `applyMenu()`；新增 `dist/agy-i18n-main.js`、`-main-menu.js`、`-main-shell.js`；`src/main_literals.rs` 定点替换通知标题与托盘状态字面量；`runtime/` 脚本以 `include_str!` 内嵌，修改后复跑 `tests/runtime_contract.rs` 与 `tests/runtime_static.rs`。
- **单词字面量模板约束**：`translator.js` 限制单词字面量模板的占位符值不得以小写单词开头（防止 `Open {appName}` 误吞 `Open in Code Search`）；当前无 JS 引擎，`tests/runtime_static.rs` 以静态契约断言覆盖运行时钩子与词库译文。
- **preload sandbox**：sandbox preload 不能 `require` 相对模块，主世界脚本以 JSON 字面量内联进 `dist/preload.js`；修改后复跑 `tests/runtime_contract.rs`。
- **沙箱隔离**：真实应用运行中 CLI 按进程名检测会拦截写入（退出码 11）；启动沙箱 `Antigravity.exe` 必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`，否则语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`。仓库所在磁盘空间不足时，沙箱可临时改放系统临时目录独立目录并在当轮整目录删除（见 `docs/testing.md` §2.7、§4.1）。
- **发布决策**：MIT 许可；仅 GitHub 仓库/Release 分发（不发布 npm）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`；工具形态仅 CLI（不提供 GUI 与包装脚本）；不提供守护模式（更新后手动 `install`，已有 `repatch-after-update` 提示）；词库终审采用抽查确认后统一改标 `reviewed`。
- **词库状态**：`locales/zh-CN/` 四份文件通过 `agcn validate`，词条均为 `ai-reviewed`；197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：会话级临时脚本/沙箱数据统一放 `.tmp/` 并清理（空间不足时用系统临时目录独立目录并删除），仓库根不得散落临时文件。

## 4. 验收命令实测记录（2026-12-29，2.0.1 轮）

```text
$ cargo test --offline --locked
cli_hardening 6 / cli_lifecycle 7 / cli_rollback 3 / cli_rollback_resilience 1 / core_hardening 5 /
full_build 7 / landing 3 / lexicon_tools 5 / locale_validation 6 / main_literals 3 /
runtime_contract 7 / runtime_static 5 / tool_commands 4（合计 13 个集成测试文件 / 62 用例，全部通过）

$ agcn --version
2.0.1

$ agcn check-version
版本一致性检查通过：v2.0.1

$ agcn validate
本地化词库校验通过。renderer-extra 197（含扫描外补充 2）/ main 270 / glossary 30 术语 8 约定 / 候选总数 293

$ agcn audit-boundaries
M4 边界静态审计（static-only）：通过；注入符号 13/13 存在

$ agcn build-patch
补丁构建验证通过：v2.0.1（基线 antigravity-2.43.1-win32-x64，合成夹具）
  minimal: 1101 B → 92627 B｜检查 6 个 JS｜patchedSha256=16752c47110eb448d2552384fa1ef5d29c02b6b3f9bb3d6f0188b496783b90a4
  full: 1101 B → 127632 B｜检查 9 个 JS｜patchedSha256=254f8cb6f493fa2950855794a73dc21836a968a2f2692f580094a81e0e5e72ff
  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过
  产物：dist/antigravity-cn-v2.0.1-source.zip（116 文件，约 309 KB）

$ dist\agcn-v2.0.1-windows-x64.exe（真实 app.asar 8f9bc53c…7703d2 隔离副本）
原版 diagnose：基线=存在｜版本=2.43.1｜锚点=正常；minimal 安装/幂等/模式切换拒绝（exit 1）/卸载逐字节还原通过；
full 安装 → diagnose 锚点=正常 → 卸载逐字节还原通过。
```

2.0.2 改动已提交 `main` 并打 `v2.0.2` 标签（推送经本机代理 `192.168.10.100:20172` 执行；2.0.0/2.0.1 及更早版本的交付记录见 `CHANGELOG.md`；远端 CI/Release 核验见 `CHANGELOG.md` [1.0.4]）。

### 4.1 本轮补测验收（2026-12-29，QA 独立复跑）

```text
$ git status --porcelain=v1
（空，复核起点工作区干净）

$ git log -1 --oneline
cd4928f refactor: 拆分模块文件并修复诊断锚点判定

$ cat VERSION
2.0.1

$ cargo fmt --all -- --check
FMT_EXIT=0

$ cargo clippy --offline --all-targets -- -D warnings
CLIPPY_EXIT=0（Finished dev profile，无告警）

$ cargo test --offline --locked
cli_hardening 6 / cli_lifecycle 7 / cli_rollback 3 / cli_rollback_resilience 1 / core_hardening 5 /
full_build 7 / landing 3 / lexicon_tools 5 / locale_validation 6 / main_literals 3 /
runtime_contract 7 / runtime_static 5 / tool_commands 4（13 个集成测试文件 / 62 用例全部通过，TEST_EXIT=0）

$ cargo run --offline --locked -- build-patch
补丁构建验证通过：v2.0.1（基线 antigravity-2.43.1-win32-x64，合成夹具）
  minimal: 1101 B → 92627 B｜检查 6 个 JS｜patchedSha256=16752c47110eb448d2552384fa1ef5d29c02b6b3f9bb3d6f0188b496783b90a4
  full: 1101 B → 127632 B｜检查 9 个 JS｜patchedSha256=254f8cb6f493fa2950855794a73dc21836a968a2f2692f580094a81e0e5e72ff
  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过
  产物：dist/antigravity-cn-v2.0.1-source.zip（116 文件，309199 B）、dist/build-report.json（BUILDPATCH_EXIT=0）

$ target\debug\agcn.exe --version / validate / check-version / audit-boundaries
2.0.1；词库校验通过（renderer-extra 197（含扫描外补充 2）/ main 270 / glossary 30 术语 8 约定 /
whitelist officialCovered 44、keepEnglish 14、excluded 40、候选总数 293）；版本一致性检查通过：v2.0.1；
M4 边界静态审计（static-only）通过，8 类系统 UI 覆盖，注入符号 13/13 存在

$ dist\agcn-v2.0.1-windows-x64.exe --version / check-version / validate / audit-boundaries
均通过（DIST_EXIT=0）；SHA-256 c39220b665b255cadba65bca1495155a5d9f8d4b7773d9ace02be14a7015465f

$ 真实安装目录复核（%LOCALAPPDATA%\Programs\antigravity）
app.asar 8,688,903 B / 8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2
Antigravity.exe 246,746,776 B / ecaae62e174d282770cd3227815a492172c44033b6e68204bcac8e28c5bca2cf
language_server.exe 256,059,616 B / 4983d9bda866057ad119e6635f268eeb1f0a6fa26d7155a703d3ca7b58152674
.gemini mtime 2026-08-12T15:38:59.0727954Z；残留进程（Antigravity/language_server/wsl）= 0；.tmp/ 为空

$ 本机环境
cargo 1.99.0 / rustc 1.99.0；MSVC 实测 14.44.35207；E 盘可用 208.6 GB、C 盘可用 23.3 GB
```

真实应用沙箱两场景（T-MENU-04 / T-SAFE-04）的构造、注入命中、菜单树、拦截回退、网络/存储与清理记录见 `docs/testing.md` §2.8。

### 4.2 2.0.2 发布轮验收（2026-12-29，本机实测）

```text
$ git status --porcelain=v1（起点）
（空，工作区干净；HEAD = 1c8c90c docs: 回填 T-MENU-04 与 T-SAFE-04 沙箱复验证据）

$ cargo fmt --all -- --check
FMT_EXIT=0

$ cargo clippy --offline --all-targets -- -D warnings
CLIPPY_EXIT=0（Finished dev profile，无告警）

$ cargo test --offline --locked
cli_hardening 6 / cli_lifecycle 7 / cli_rollback 3 / cli_rollback_resilience 1 / core_hardening 5 /
full_build 7 / landing 3 / lexicon_tools 5 / locale_validation 6 / main_literals 3 /
runtime_contract 7 / runtime_static 5 / tool_commands 4（13 个集成测试文件 / 62 用例全部通过，TEST_EXIT=0）

$ cargo build --release --locked --offline
（PATH 加入 MSVC 14.44.35207 bin、LIB 指向 lib\x64 与应急导入库）Finished `release` profile [optimized] target(s) in 39.14s

$ dist\agcn-v2.0.2-windows-x64.exe --version / check-version / validate / audit-boundaries
2.0.2；版本一致性检查通过：v2.0.2；词库校验通过（renderer-extra 197（含扫描外补充 2）/ main 270 /
glossary 30 术语 8 约定 / whitelist officialCovered 44、keepEnglish 14、excluded 40、候选总数 293）；
M4 边界静态审计（static-only）通过，8 类系统 UI 覆盖，注入符号 13/13 存在（DIST_EXIT=0）

$ dist\agcn-v2.0.2-windows-x64.exe build-patch
补丁构建验证通过：v2.0.2（基线 antigravity-2.43.1-win32-x64）
  minimal: 1101 B → 92627 B｜检查 6 个 JS｜patchedSha256=16752c47110eb448d2552384fa1ef5d29c02b6b3f9bb3d6f0188b496783b90a4
  full: 1101 B → 127632 B｜检查 9 个 JS｜patchedSha256=254f8cb6f493fa2950855794a73dc21836a968a2f2692f580094a81e0e5e72ff
  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过
  产物：dist/antigravity-cn-v2.0.2-source.zip（116 文件，314779 B）

$ cargo run --offline --locked -- build-patch
同上（BUILDPATCH_EXIT=0）；dist/build-report.json 已更新（toolVersion 2.0.2）

$ 产物与哈希（dist/ 已 gitignore，不随提交分发；旧 2.0.1 产物已移除；哈希为测量当次产出，重跑 build-patch 后源码包随工作树更新、哈希随之变化）
dist/agcn-v2.0.2-windows-x64.exe     2,237,440 B  SHA-256 0f8295207638bbbaa344ebf130d4b5d2c848bdc12f4180b12d075a81bb16699f
dist/antigravity-cn-v2.0.2-source.zip   314,779 B  SHA-256 7c98a678eeadf792d0e73740d9a656b2db7fe1ee7a0bc7e52efaca708bf1a9c5
dist/build-report.json                    2,196 B  SHA-256 027763304ea2fbbd8bafac96b9723c8d13516adc71a3f4bd7a9e5e2f0faa06e0

$ 本机环境
cargo 1.99.0（5f94df478 2026-08-27）/ rustc 1.99.0（b940084d7 2026-09-28）；MSVC 14.44.35207
```

本轮仅版本号与文档同步 + 产物重建，未改产品源码、未重跑真实应用沙箱；2.0.1 轮次的 T-MENU-04 / T-SAFE-04 真实应用沙箱证据（`docs/testing.md` §2.8）仍为当前有效记录，其余手工边界仍列在 `docs/TASKS.md` T-M4-01。

