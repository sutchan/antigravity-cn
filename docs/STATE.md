# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v5.0 |
| 日期 | 2026-12-29 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |

## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`2.0.0`**（Rust 重构版；`VERSION`、`Cargo.toml`、`Cargo.lock` 已同步）。M0～M4 核心完成（M2 词条仍为 `ai-reviewed`，人工终审 T-M2-01 待用户抽查确认）；版本历史与各版本修复见 `CHANGELOG.md`，测试证据见 `docs/testing.md`。
- 本轮（2026-12-29，1.0.6 → 2.0.0）：用 Rust 重构整套程序项目与汉化补丁工具链——单一二进制 `agcn`（库 `antigravity_cn`）实现全部补丁命令（`install/uninstall/status/diagnose`）与工具子命令（`validate/check-version/audit-boundaries/review-lexicon/build-patch`），词库/基线/运行时脚本以 `include_str!` 编译期内嵌；删除旧 Node.js 实现（`patch/`、`scripts/`、`package.json`、`tests/*.test.mjs`），全部自动化测试改写为 Rust 集成测试（`tests/*.rs`，13 个文件 / 61 用例）；同步更新 README、PROMPT、CHANGELOG、`docs/*.md`、`.github/` 文档与工作流、Vercel 落地页与安全头。
- 停点：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline` 全绿（13 个集成测试文件 / 61 用例）与 `agcn build-patch`（v2.0.0）通过；2.0.0 改动尚未提交/推送。剩余人工边界（已登录 profile 设置页/横幅、真实系统对话框、托盘点击/通知、SSH/远程/设备授权/计算机使用问答、WSL 菜单项、聊天区 DOM、T-SAFE-04 低负载复验）保留在 `docs/TASKS.md` T-M4-01，不宣称全部手工验收通过。

## 2. 下一步

按 `docs/TASKS.md` 推进：用户抽查词库对照表后完成 T-M2-01 改标 `reviewed`（`agcn review-lexicon --out <文件>`）；剩余人工边界验收（T-M4-01，需登录态或桌面交互）；T-M5-01 持续维护。开始前先实查 `git status`、`git log`、`VERSION`/`Cargo.toml` 并跑 `cargo test --offline` 确认基线。

## 3. 已知坑与约束

- **验收基线**：`cargo fmt --all -- --check`、`cargo clippy --offline --all-targets -- -D warnings`、`cargo test --offline`（13 个集成测试文件 / 61 用例，其中 `tests/tool_commands.rs` 以子进程方式端到端验证 `--version/--help/validate/check-version/build-patch`）、`cargo run --offline -- build-patch`；CI 为 `.github/workflows/ci.yml`（`windows-latest` / Rust stable，运行 `cargo fmt`/`cargo clippy`/`cargo test --locked`/`cargo run --locked -- build-patch`）。
- **版本一致性门禁**：`src/check_version.rs`（`agcn check-version`）校验 `VERSION` 与 `Cargo.toml`、README 徽章与当前状态标题、`CHANGELOG.md` 版本小节、`docs/install-deploy.md` 的 `"toolVersion"` 与 `查看工具版本（<x>）`、`docs/usage.md` `（当前 \`<x>\`）`、`docs/architecture.md` `"toolVersion"` 及两项工作流关键步骤。
- **回滚用例注入点**：`src/install.rs` 的 `InstallDeps` 支持注入 `atomic_write` / `remove_if_exists` / `list_processes`（仅库 API，不增加 CLI 绕过开关）；`tests/cli_rollback.rs` 与 `tests/cli_rollback_resilience.rs` 覆盖 T-PAT-08/09。
- **本地构建链接器**：本机若缺 Windows SDK 导入库导致 `link.exe` 找不到 `kernel32.lib`，需先准备 `.tmp/msvc-lib` 与 `LIB`/`PATH`（会话级临时目录，任务结束清理）；或使用具备完整 MSVC 构建工具的环境。
- **真实基线实测（2.43.1）**：真实 `app.asar` 8,688,903 B，SHA-256 `8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`；`Antigravity.exe` `ecaae62e…c5bca2cf`；`resources\bin\language_server.exe` `4983d9bd…7b58152674`；真实 `.gemini` mtime `2026-08-12T15:38:59.0727954Z`。
- **full 模式注入**：`dist/main.js` 两处唯一锚点注入 `install()` / `applyMenu()`；新增 `dist/agy-i18n-main.js`、`-main-menu.js`、`-main-shell.js`；`src/main_literals.rs` 定点替换通知标题与托盘状态字面量；`runtime/` 脚本以 `include_str!` 内嵌，修改后复跑 `tests/runtime_contract.rs` 与 `tests/runtime_static.rs`。
- **单词字面量模板约束**：`translator.js` 限制单词字面量模板的占位符值不得以小写单词开头（防止 `Open {appName}` 误吞 `Open in Code Search`）；当前无 JS 引擎，`tests/runtime_static.rs` 以静态契约断言覆盖运行时钩子与词库译文。
- **preload sandbox**：sandbox preload 不能 `require` 相对模块，主世界脚本以 JSON 字面量内联进 `dist/preload.js`；修改后复跑 `tests/runtime_contract.rs`。
- **沙箱隔离**：真实应用运行中 CLI 按进程名检测会拦截写入（退出码 11）；启动沙箱 `Antigravity.exe` 必须同时重定向 `USERPROFILE`、`HOME`、`APPDATA`、`LOCALAPPDATA` 并传 `--user-data-dir`，否则语言服务器会读写真实 `%USERPROFILE%\.gemini\antigravity`。仓库所在磁盘空间不足时，沙箱可临时改放系统临时目录独立目录并在当轮整目录删除（见 `docs/testing.md` §2.7、§4.1）。
- **发布决策**：MIT 许可；仅 GitHub 仓库/Release 分发（不发布 npm）；仅支持 Windows 10/11 x64 + Antigravity `2.43.1`；工具形态仅 CLI（不提供 GUI 与包装脚本）；不提供守护模式（更新后手动 `install`，已有 `repatch-after-update` 提示）；词库终审采用抽查确认后统一改标 `reviewed`。
- **词库状态**：`locales/zh-CN/` 四份文件通过 `agcn validate`，词条均为 `ai-reviewed`；197 renderer / 270 main / 30 术语 / 293 候选。
- **临时文件**：会话级临时脚本/沙箱数据统一放 `.tmp/` 并清理（空间不足时用系统临时目录独立目录并删除），仓库根不得散落临时文件。

## 4. 验收命令实测记录（2026-12-29，2.0.0）

```text
$ cargo test --offline
cli_hardening 6 / cli_lifecycle 6 / cli_rollback 3 / cli_rollback_resilience 1 / core_hardening 5 /
full_build 7 / landing 3 / lexicon_tools 5 / locale_validation 6 / main_literals 3 /
runtime_contract 7 / runtime_static 5 / tool_commands 4（合计 13 个集成测试文件 / 61 用例，全部通过）

$ agcn --version
2.0.0

$ agcn build-patch
补丁构建验证通过：v2.0.0（基线 antigravity-2.43.1-win32-x64，合成夹具）
  minimal / full 报告写入 dist/build-report.json；生命周期 minimal/full 通过
产物：dist/antigravity-cn-v2.0.0-source.zip
```

2.0.0 尚未提交/推送（1.0.4 及更早的远端 CI/Release 核验见 `CHANGELOG.md` [1.0.4]）。
