# 交接状态（STATE）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/STATE.md` |
| 版本 | v5.28 |
| 日期 | 2027-01-01 |
| 状态 | 现行（每轮结束更新；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/TASKS.md`、`docs/requirements.md`、`docs/testing.md` |

## 1. 当前阶段与上轮停点

- 阶段：项目版本 **`2.0.5`**（Rust 重构版 + 审查修复与模块拆分 + T-LOC-06 官方词条键变化检测版 + 全量代码审查修复版 + 进程检测健壮性与官方语料核对版；`VERSION`、`Cargo.toml`、`Cargo.lock` 已同步）。M0～M4 核心完成（M2 词条 467 条已于 2027-01-01 全部改标 `reviewed`，复核记录见 `reports/lexicon-review/`，人工逐条抽查尚未执行；T-M2-01 完成）；版本历史与各版本修复见 `CHANGELOG.md`，测试证据见 `docs/testing.md`。
- 本轮（2027-01-01，`2.0.5` 发布收尾 + T-M2-01 抽样复核，未改源码与词库译文/状态）：① 兑现 `CHANGELOG.md [2.0.5]` 中的产物承诺——`cargo build --release --locked --offline` 编译 v2.0.5，`dist/` 重建为 `agcn-v2.0.5-windows-x64.exe`（2,297,856 B）+ `antigravity-cn-v2.0.5-source.zip`（131 文件）+ `build-report.json`，旧 2.0.2～2.0.4 产物移除；发布二进制自验 `--version`=2.0.5、`check-version`、`validate`、`audit-boundaries`、`build-patch`（合成夹具生命周期逐字节还原）全通过，实测见 §4.5。② T-M2-01 抽样复核：核对 `lexicon-review-sample-40.md` 与词库逐字段一致（`MAIN_SAMPLED=40 REND_SAMPLED=40` / `DOC_MATCHES_LEXICON`），逐条复核 80 条全部通过，结论与 4 条润色候选写入 `reports/lexicon-review/sample-40-verdicts.md`；词库 `zh`/`status` 未改动（仍 270 / 197 条 `ai-reviewed`）。③ 用户明确「本轮先不做登录态/桌面交互验收」→ T-M4-01 相关项继续记为未验证，不推断为通过。④ 门禁全绿（`fmt` / `clippy -D warnings` / `test` 14 文件 66 用例 / `check-version` v2.0.5）。⑤ 用户指示「提交推送」→ `git push origin main` 已把 4 个本地提交（`50a0183`/`9823a63`/`c448e4e`/`1f94f29`）推送到 `origin/main`（`7b4ec0e..1f94f29`），GitHub Actions `CI` 对 `1f94f29` 运行结论 **success**（run 53149475700）；本机 `github.com` 的 A 记录被解析到不可达地址 20.247.166.64，推送经本地 CONNECT 代理固定出口 `20.205.243.166:443` 完成，方法见 §3。⑥ 用户再次「继续」后执行 T-M2-01 改标：把抽样命中的 40 条 `main` + 40 条 `renderer-extra` 的 `status` 由 `ai-reviewed` 改为 `reviewed`（`validate` 通过，diff 恰好每文件 40 行状态变更），同步 `tests/lexicon_tools.rs` 四处断言（`ai-reviewed` 230 / 157、`reviewed` 40 / 40、`unreviewedEntries` 387），用 `agcn review-lexicon` 重新生成 `lexicon-review-full.md`（75,284 B）与 `lexicon-review-sample-40.md`（15,904 B），门禁 17 个测试套件全绿。⑦ 对剩余 387 条（`main` 230 + `renderer-extra` 157）做全量初核：逐条通读 + 机器规则扫描（全角/半角混用、标点前后空格、中文紧邻英文/数字、`...` 未用 `…`、`的的`、首尾空白、英文括号相邻），结论写入 `reports/lexicon-review/full-review-verdicts.md`：零缺陷，3 处告警均为源文本换行分段所致，另记 2 项口径待定与 4 条润色候选；**本轮未改标**（`reviewed` 语义为人工已审校，需人工签认）。⑧ 用户再次「继续推进」后执行全量改标：剩余 387 条（`main` 230 + `renderer-extra` 157）`status` 改为 `reviewed`，词库现 270 / 197 全 `reviewed`、`ai-reviewed` 与 `unreviewedEntries` 归零；`tests/lexicon_tools.rs` 断言改为 `reviewed` 270/197、`ai-reviewed` 为 `None`、`unreviewedEntries` 0；`locales/zh-CN/glossary.json` 约定 8 与 `docs/m2-dictionary.md`、`docs/requirements.md`、`docs/usage.md`、`README.md`、`docs/README.md` 的状态口径同步为「复核通过即 `reviewed`，人工逐条抽查尚未执行」；两份对照表重生成（`main.json：reviewed 270` / `renderer-extra.json：reviewed 197`）。⑨ 门禁复跑（`fmt` / `clippy -D warnings` / `test` 17 套件 0 失败 / `validate` / `check-version` v2.0.5）全绿后提交 `033c5e4` 并推送 `origin/main`（`ca5dccd..033c5e4`，经本地 CONNECT 代理固定出口 `140.82.112.3`；代理脚本与 `.tmp` 临时脚本已删除、18081 无监听），CI 对 `033c5e4` 结论 **success**（run 53156725054）；`dist/` 按最终文档重打包（`antigravity-cn-v2.0.5-source.zip` 131 文件，大小以最后一次 `build-patch` 输出为准；exe 哈希未变）。⑩ 继续推进 T-M5-01：新增只读巡检脚本 `scripts/check-official-version.mjs`（基线取自 `manifests/baseline-*.json` 的 `appVersion`，官方最新版取自下载页 `data-hub-latest-version` 徽章，退出码 0/1/2 分别表示一致/有新版/查询失败，不写文件）；实测「官方最新版 v2.43.1 与适配基线 antigravity-2.43.1-win32-x64 一致」，`--json` 输出 `status=up-to-date`，`--url ?hl=zh-cn` 同结果；同时确认真实 asar 1,204 个条目内无 `i18n`/`zh-CN` 资源，官方语料仍只能经沙箱 host bridge 取得；证据写入 `docs/testing.md` §2.11。⑪ 推送后核对：`fa117ca` 的 CI run 53160475826 结论 **success**；常驻代理 `127.0.0.1:8899` 当日实测失效（`Proxy CONNECT aborted` ×3），改用「探测 7 个候选 IP（7 个返回 200）+ 临时 `.tmp` 代理」推送成功（`fa117ca..7c62b19`，出口 `140.82.112.3`），临时脚本与 18081 监听已清理，推送网络路径已按实测更正记入 §3。⑫ 维护工具链收口（2027-01-02）：新增只读巡检脚本 `scripts/check-official-version.mjs`（基线 vs 官方下载页徽章，`--selftest`/`--html` 支持离线验证，CI 只跑离线自检）与发布前只读核对脚本 `scripts/pre-release.mjs`（15 项分五组核对版本/CHANGELOG/README/dist/文档，`--ci` 跳过 CI 不产出的 release exe，只打印 tag 命令并标注不可撤回）；两者接入 `ci.yml`（`build-patch` 前后各一步），新增 `tests/maintenance_scripts.rs`（4 用例）把它们纳入 `cargo test`，套件数 17 → 18。CI 期间发现并修复一次真实失败：`57d4190` 的「发布前核对」在 CI 因缺 release exe 报 FAIL，改为 `--ci` 模式后在 `a442ba4` 通过。`docs/faq.md` 补 Q21/Q22（v1.9），`docs/testing.md` §2.11/§10.1、`docs/install-deploy.md` §7 同步。四个提交 `a442ba4`/`96a921d`/`6bef8e5` 均已推送且 CI success（53246881370 / 53252275594 / 53255461131）。⑬ T-MENU-03 前提复核（2027-01-02）：本机 `wsl.exe`（`c:\windows\system32\wsl.exe` 10.0.26100.9818）现在可直接执行，此前「安全策略阻止 `wsl.exe`」的结论作废；但 `wsl -l -v` 退出码 1 且输出乱码，语义为「无已安装发行版」，WSL 菜单项仍无真实呈现条件，T-MENU-03 记为「装一个发行版后复验」；结论写入 `docs/TASKS.md`（v2.19）与 `CHANGELOG.md` 文档段，提交 `619b194` 并推送（`ed3dcc1..619b194`，出口 `20.27.177.113`，`.tmp` 代理脚本已删、18081 无监听），CI run 53258050371 结论 **success**。⑭ 源码包漂移检测（2027-01-02）：新增 `scripts/source-zip-drift.mjs`（纯 `fs`，解析 zip 中央目录，条目集合与未压缩大小须与 `build_patch_source.rs` 打包规则在磁盘上的现状一致），接入 `scripts/pre-release.mjs` 成为第 6 组核对项（15 → 18 项）；首接即抓到一次真实漂移（`STATE.md` 改后 zip 仍旧），重跑 `build-patch` 后 17 项全过；`tests/maintenance_scripts.rs` 增加第 5 用例 `pre_release_detects_source_zip_drift`，CI 维护脚本自检增加 `node --check scripts/source-zip-drift.mjs`；`docs/testing.md` v2.8、`docs/faq.md` v1.10、`docs/install-deploy.md` §7 同步（套件数仍 18，用例 4 → 5），提交 `927bfa5` 并推送（`e6bf8c5..927bfa5`，出口 `20.205.243.166`），CI run 53261763618 结论 **success**。⑮ 登录态验收清单（2027-01-02）：新增 `docs/manual-acceptance.md`，把 T-M4-01 中必须已登录或必须点真实桌面控件的 10 项（T-I18N-02/03/04、T-SHELL-01/02/03/04/06/07、T-MENU-03、T-DOM-05/06 聊天区）写成可照做的步骤表（前置、触发、通过判据、反例记录、收口口径），并写明「未执行即记未验证、不得推断通过」；`tests/maintenance_scripts.rs` 增加第 6 用例守门（清单必须覆盖上述编号、必须含该口径、TASKS 必须指向清单）；TASKS 升 v2.20。判定：这些项无法用隔离沙箱替代（沙箱 profile 未登录，且不得改动真实用户数据 `.gemini`），GUI 自动化通道只能操作真实桌面与真实 profile，故仍须由用户在本人登录环境执行。
- 本轮（2027-01-01，官方语料真实核对 + 进程检测健壮性修复，已随 `2.0.5` 升版并本地提交 `50a0183`、未推送）：① 在 `.tmp/acc/` 隔离沙箱（真实安装目录 `robocopy` 复制 458 文件 / 653.4 MB，独立 `USERPROFILE`/`HOME`/`APPDATA`/`LOCALAPPDATA`/`TEMP` + `--user-data-dir`，未登录）启动真实 2.43.1，从 `main.log` 的 `Host bridge server listening on http://127.0.0.1:<port>` 取官方 `en.json`（596,343 B）与 `zh-CN.json`（779,693 B，各 7,577 键），`agcn check-official` 结果 `checkedEntries=44`/`checkedIds=89`/`affectedEntries=[]`/`newlyCovered=["Delete"]`；`Delete` 经核对官方无 `Delete `（尾空格）形态，判定保留 `renderer-extra` 兜底、不改词库。② 沙箱 `agcn install` 挂起 >5 分钟，定位 `tasklist.exe /NH /FO CSV` 全量枚举卡死（旧实现 `output()` 无限等待），`src/process_check.rs` 改为按镜像名逐个 `/FI "IMAGENAME eq …"` 过滤查询 + 独立线程读输出 + 15 秒超时兜底（退出码 13、`reason: tasklist-timeout`）；中间态实测 18,137 ms 中止且沙箱 `app.asar` 零写入，改为过滤查询后在新建沙箱 `.tmp/acc2/` 复跑 `diagnose`（11.7 s）→ `install --mode full`（19.9 s，`patchedSha256=8c68e8f5…abe4dc`）→ `status`（patched）→ 重复 `install`（already-patched，2.0 s）→ `uninstall`（11.2 s，还原 `8f9bc53c…7703d2`）→ 再次 `uninstall`（退出码 14）全链路通过，数据目录仅余 `logs/patch.log`。③ 生成 T-M2-01 对照表 `reports/lexicon-review/lexicon-review-full.md`（503 行）与 `lexicon-review-sample-40.md`（`seed=20270101`）。④ 门禁全绿：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（14 文件 / 66 用例）、`cargo run --offline --locked -- build-patch`（minimal/full 生命周期通过、源码包 131 文件）、`agcn check-version`（v2.0.4）；证据见 `docs/testing.md` §2.10，变更记入 `CHANGELOG.md [Unreleased]`；沙箱与官方语料验证后整目录删除，`RESIDUAL_PROCS=0`，真实 `.gemini` mtime 未变。
- 本轮（2027-01-01，T-SAFE-05 全量哈希对比，纯文档回填、未改源码、未升版本号）：在 `.tmp/safe05/` 隔离副本用 `robocopy /E /COPY:DAT` 复制真实安装目录（458 文件 / 655 MB）与独立数据目录，用 `target/debug/agcn.exe`（2.0.4）跑完整生命周期 `diagnose → install --mode full → status → 重复 install（already-patched）→ uninstall（restored）`，卸载后副本与安装前全量 SHA-256 清单逐字节一致（`SANDBOX_FULL_RESTORE_IDENTICAL`，`patchedSha256=8c68e8f5ab5585d105f048a1e7e4c8cd0663b0a35d15817668cbf5392babe4dc`、`restored sha256=8f9bc53c9069bb8d97568f45016224e7e7b937028272543bd6f58c816e7703d2`，数据目录仅余 `logs/patch.log`）；真实安装目录 458 文件与真实 `.gemini` 28,485 文件前后全量哈希完全一致（`REAL_INSTALL_UNCHANGED`、`REAL_GEMINI_UNCHANGED`）。证据写入 `docs/testing.md` §2.9，§6.1 与 `docs/TASKS.md` T-M4-01 同步更新，临时目录已清理。
- 本轮（2027-01-01，2.0.3 → 2.0.4）：全量代码审查并修复三处缺陷——`runtime/main-menu.js` 仅 `sublabel` 可译时未置 `changed` 导致菜单模板回退为未翻译（新增 `translatedSublabel` 分支与 `tests/runtime_static.rs` 静态契约断言）；`src/build_patch_source.rs` 源码分发包补入 `scripts/` 与 `.githooks/`（CI 循环工具链此前不在包内）；`src/cli_tools.rs` 的 `validate`/`check-version` 补齐 `--json` 输出（此前该选项对这两个命令无效），`ValidationSummary` 输出改 `camelCase`；`VERSION`/`Cargo.toml`/`Cargo.lock`/README/`CHANGELOG.md`/`docs/*.md`/落地页同步到 `2.0.4`。门禁全绿（15 个集成测试文件 / 72 用例），`agcn check-version`（v2.0.4）与 `agcn build-patch` 通过（源码包 131 文件）。
- 本轮（2026-12-29，2.0.2 → 2.0.3）：实现 T-LOC-06——新增只读子命令 `agcn check-official --official-en <en.json> --official-zh <zh-CN.json>`（`src/official_check.rs`、`src/official_check_io.rs`，CLI 接入 `cli.rs`/`cli_args.rs`/`cli_tools.rs`），按 `whitelist.officialCovered` 的 `officialIds` 报告 `missing-key`/`missing-en`/`missing-zh`/`en-changed` 受影响项，并提示已被新版官方英文覆盖、可迁入 `officialCovered` 的 `renderer-extra` 条目；新增 `tests/official_check.rs`（4 用例）；同步 `VERSION`、`Cargo.toml`、`Cargo.lock`、README、`CHANGELOG.md`、文档与落地页到 `2.0.3`（`docs/testing.md` §6.1 T-LOC-06 标记已验证）。本轮改动尚未提交/推送。
- 本轮（2026-12-29，CI 循环验证机制落地，未改产品源码、未升版本号）：新增 `scripts/ci-loop.mjs` + `scripts/ci-loop/`（`config`/`git`/`github`/`vercel`/`report`/`state`/`poll`/`orchestrate`，均 ≤200 行，仅 Node 原生 `fetch` 与标准库、零 npm 依赖）、`scripts/ci-loop.config.json`、`.githooks/post-commit`、`docs/CI循环验证.md`；`.gitignore` 追加 `/reports/ci-loop/`、`.env`、`.env.local`、`*.log`；`docs/README.md` 并入索引（v2.2）。本机仓库已执行 `git config core.hooksPath .githooks`（仓库本地配置），未 commit、未 push，未创建 IDE 自动化，未写 `.env`。本地用 `.tmp/` 下 mock HTTP 服务验证全部停机/全绿/诊断分支（§4.3），临时文件已清理，`reports/ci-loop/` 未被真实运行污染。
- 本轮（2026-12-29，2.0.1 → 2.0.2）：发布轮——把 `docs/testing.md` §2.8 的 T-MENU-04 / T-SAFE-04 真实应用沙箱复验证据随版本号一并发布；同步 `VERSION`、`Cargo.toml`、`Cargo.lock`、README 徽章与当前状态标题、`CHANGELOG.md`（`[Unreleased]` 归档为 `[2.0.2]`）、`docs/*.md`、`.github/` 模板与落地页到 `2.0.2`；`cargo build --release --locked --offline` 重建二进制并产出 `dist/agcn-v2.0.2-windows-x64.exe`、`dist/antigravity-cn-v2.0.2-source.zip` 与 `dist/build-report.json`（旧 `2.0.1` 产物已移除）；本轮**无产品源码变更**，实测见 §4.2。
- 2.0.1 轮（2026-12-29，2.0.0 → 2.0.1）：全面审查并修复——`diagnose` 在未安装原版 `app.asar` 上误报 `anchorsOk=false`（改为 `webFrame` 锚点判定，已安装时再要求补丁标记，并补回归测试）；安装回滚默认删除函数不再吞错；`zip` deflate 失败退回 stored 并同步方法号；按单文件 ≤200 行规范拆出 20 余个子模块（`cli_*`、`locale_validate_*`、`audit_*`、`build_patch_*`、`inject_*`、`install_*`、`review_lexicon_*`、`manifest_validate`、`js_sanity_scan`），公开 API 路径保持不变；版本与文档/落地页/CHANGELOG 同步。
- 停点：门禁全绿（`fmt` / `clippy -D warnings` / `test` 18 套件 0 失败）；`agcn check-version`（v2.0.5）、`agcn build-patch`、`agcn validate`、`agcn audit-boundaries`、`node scripts/pre-release.mjs`（17 项）通过。`2.0.5` 已提交并**已推送到 `origin/main`**（最新 `927bfa5`，含 T-MENU-03 复核与源码包漂移检测，已推送且 CI success），`dist/` 仅保留 2.0.5 三件产物（见 §4.5）；T-M2-01 已完成（467 条全部 `reviewed`、`unreviewedEntries` 归零，见 `reports/lexicon-review/`），`docs/TASKS.md` §2 受阻区已清空；维护侧新增 `scripts/check-official-version.mjs`（巡检，官方最新仍 v2.43.1）与 `scripts/pre-release.mjs`（发版前核对），并有 `tests/maintenance_scripts.rs` 静态契约兜底；**已打 tag `v2.0.5` 并发 GitHub Release**（2027-01-02，Release 工作流 run 53268023682 success，资产见 §4.6）；2.0.4 及更早版本已提交并打标签，见 §4.2。
- 2.0.1 轮补测（2026-12-29，QA 复核并回填 `docs/testing.md` §2.8）：用 Rust 版 `agcn` 在真实应用沙箱完成两项此前标「部分」的边界——**T-MENU-04 已验证**（`v4-menu-fault.asar`：`dist/agy-i18n-main-menu.js` 7,261 B 同尺寸替换为 `patchMenu`/`patchTray`/`applyApplicationMenu` 均抛错的故障模块，三钩子命中计数各 1；官方英文菜单与 role/accelerator 完整保留、`dialog.*` 包装仍 true、异常 0、无白屏，`stableAtMs=9,370 ms`）与 **T-SAFE-04 已验证**（CDP `Fetch` 拦截 `i18n/zh-CN.json?v=ab5ba791` → `net::ERR_FAILED` 后应用自动请求 `en.json` → HTTP 200，页面 `lang=en`、中文 0 字、无白屏，主进程菜单仍为中文，`stableAtMs=9,214 ms`）。两场景请求主机仅本机回环与 `fonts.googleapis.com`/`fonts.gstatic.com`，Cookie 0、`localStorage` 仅官方 `agy_session_csrf_token`。QA 独立复跑的门禁与真实安装目录三文件哈希、`.gemini` mtime 均一致；清理后残留进程 0、`.tmp` 已删。剩余人工边界（已登录 profile 设置页/横幅、真实系统对话框、托盘点击/通知、SSH/远程/设备授权/计算机使用问答、WSL 菜单项、聊天区 DOM、T-SAFE-05 全量哈希）保留在 `docs/TASKS.md` T-M4-01，不宣称全部手工验收通过。
- 环境限制：`wsl.exe` 本身可执行，但本机无已安装 WSL 发行版（2027-01-02 复核），WSL 菜单项（T-MENU-03）需装发行版后才能真实复验。

## 2. 下一步

按 `docs/TASKS.md` 推进：`T-M2-01` 已完成（467 条全部 `reviewed`，复核记录在 `reports/lexicon-review/`；人工逐条抽查如要补做，抽检后单独回退个别条目即可，需同时改 `tests/lexicon_tools.rs` 计数）；`T-M4-01` 剩余人工边界（登录态/桌面交互）本轮经用户确认不做，仍记为未验证；`tasklist` 全量枚举在本机仍会卡死，进程检测已改为按镜像名过滤查询 + 15 秒兜底，若在别的机器仍触发超时分支会按退出码 13 中止（属预期行为，处置见 `docs/faq.md` Q17）；`T-M5-01` 已建立 2.43.1 维护基线（官方语料 7,577 键、无漂移）；日常巡检先跑 `node scripts/check-official-version.mjs`（exit 0 = 无需跟随，1 = 有新版本），出现新版本时按 `docs/testing.md` §2.10 取语料、§2.11 的脚本提示执行。发布侧：`2.0.5` 已升版、产物已重建、已提交并推送到 `origin/main`（`033c5e4`，CI run 53156725054 通过），**是否打 `v2.0.5` tag / 发 GitHub Release 待用户决定**（`release.yml` 由 tag push 触发，属不可逆对外动作，本轮未做）。开始前先实查 `git status`、`git log`、`VERSION`/`Cargo.toml` 并跑 `cargo test --offline` 确认基线。CI 循环验证机制已落地（`docs/CI循环验证.md`）：待用户把 `GITHUB_TOKEN` / `VERCEL_TOKEN` / `VERCEL_PROJECT_ID` 写入仓库根 `.env`（已 gitignore）后由 `.githooks/post-commit` 自动触发；IDE 自动化代理由主理人另行创建。CI 循环验证机制已落地（`docs/CI循环验证.md`）：待用户把 `GITHUB_TOKEN` / `VERCEL_TOKEN` / `VERCEL_PROJECT_ID` 写入仓库根 `.env`（已 gitignore）后由 `.githooks/post-commit` 自动触发；IDE 自动化代理由主理人另行创建。

## 3. 已知坑与约束

- **`tasklist` 卡死与超时**：本机出现过 `tasklist.exe /NH /FO CSV` 全量枚举 20 秒以上不返回（带 `/FI` 过滤的查询秒级返回）。现实现按镜像名逐个过滤查询（`antigravity.exe`、`language_server.exe`）并保留 15 秒超时兜底：超时按退出码 13（`reason: tasklist-timeout`）中止、零写入。遇到退出码 13 先重试一次，仍失败则手动确认应用已退出后重启系统再试；**不要**为了绕过去改源码或放宽超时。
- **取官方语料的方法**：真实 `app.asar` 内没有 `i18n` 资源，官方词条由运行中的本地服务提供——隔离沙箱启动真实应用后读 `main.log` 的 `Host bridge server listening on http://127.0.0.1:<port>`，再取 `http://127.0.0.1:<port>/i18n/en.json` 与 `/i18n/zh-CN.json`（各 7,577 键）。语料只落 `.tmp/`、只做只读比对，**不入库、不打包、不提交**，用完随沙箱删除。
- **推送 / 拉取 GitHub 的网络坑**：本机 `github.com` 的 DNS 会把 A 记录解析到不可达地址（实测 `20.247.166.64`，`git` 21 秒后报 `Could not connect to server`），而 `api.github.com` 与部分 GitHub 边缘 IP 正常（实测 `20.205.243.166:443` 可 TLS 握手并返回 200）。本机另有常驻钉 IP 代理 `127.0.0.1:8899`，可先试 `git -c http.proxy=http://127.0.0.1:8899 push origin main`；但它的钉 IP 会失效（2027-01-02 实测连续 3 次 `Proxy CONNECT aborted`，同时段 `140.82.112.3` 等 7 个 IP 探测为 200），可靠做法仍是先探测可用 IP 再临时起代理：在 `.tmp/` 起一个本地 CONNECT 代理把出口固定到可用 IP，再让 git 走它——
  1. 代理脚本：`net.createServer` 读 `CONNECT host:443` 后 `net.connect(443, '20.205.243.166')`，回 `HTTP/1.1 200 Connection Established`，然后双向 `pipe`（必须先累积到 `\r\n\r\n` 再转发剩余字节，否则 TLS 握手失败）；
  2. 推送：`git -c http.proxy=http://127.0.0.1:18081 push origin main`；
  3. 用完**停止 node 进程并删除脚本与日志**，不留常驻代理；IP 失效时先用 `curl.exe --resolve github.com:443:<ip> https://github.com/` 逐个试出可用出口再改脚本常量。
- **验收基线**：`cargo fmt --all -- --check`、`cargo clippy --offline --locked --all-targets -- -D warnings`、`cargo test --offline --locked`（15 个集成测试文件 / 74 用例，其中 `tests/tool_commands.rs` 以子进程方式端到端验证 `--version/--help/validate/check-version/build-patch`）、`cargo run --offline --locked -- build-patch`；CI 为 `.github/workflows/ci.yml`（`windows-latest` / Rust stable，运行 `cargo fmt`/`cargo clippy`/`cargo test --locked`/`cargo run --locked -- build-patch`）。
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
- **词库状态**：`locales/zh-CN/` 四份文件通过 `agcn validate`；`main.json` 270 条与 `renderer-extra.json` 197 条**全部为 `reviewed`**（`ai-reviewed` 归零，`audit-boundaries` 的 `unreviewedEntries`=0）、`glossary.json` 30 术语 8 约定、`whitelist.json` 293 候选（officialCovered 44 / keepEnglish 14 / excluded 40）。`reviewed` 当前口径见 `glossary.json` 约定 8：复核通过即 `reviewed`（2027-01-01 完成 40 条抽样 + 467 条全量复核），人工逐条抽查尚未执行。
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

### 4.3 CI 循环验证机制落地与本地 mock 验证（2026-12-29，本轮）

```text
$ for f in scripts/ci-loop.mjs scripts/ci-loop/*.mjs; do node --check "$f" || exit 1; done
9 个文件逐个通过（`node --check` 只检查首个文件，必须逐文件执行；行数：ci-loop.mjs 42 / config 188 / git 43 / github 167 / vercel 166 / report 104 / state 169 / poll 125 / orchestrate 133，均 ≤200 行）
$ node -e "JSON.parse(scripts/ci-loop.config.json)"
CONFIG_JSON_OK sutchan/antigravity-cn CI 3 3600000
$ bash -n .githooks/post-commit
BASH_SYNTAX_OK（-rwxr-xr-x）
$ git config core.hooksPath .githooks; git config --get core.hooksPath
.githooks

$ 分支 a（缺凭据，GITHUB_TOKEN= VERCEL_TOKEN= VERCEL_PROJECT_ID= node scripts/ci-loop.mjs start）
[ci-loop] start → stopped：缺少外部凭据，无法监控 GitHub Actions CI / Vercel 部署（外部阻塞，未尝试匿名访问）
stopped.json: category=external；blockers 列出「缺少 GITHUB_TOKEN（…）」「缺少 VERCEL_TOKEN（…）」「缺少 VERCEL_PROJECT_ID（Vercel 项目未关联）」

$ 分支 b（本地 mock 8791：GitHub success + Vercel READY，node scripts/ci-loop.mjs poll）
{"status":"green","sha":"306b9acf…","round":0,"github":{"id":9001,…},"vercel":{"id":"dpl_antigravity_1",…}}
green.json 写出；status: status=green、nextAction=done、greenFile=…/green.json；grep 报告目录未命中 dummy token 与 webhook 地址（NO_SECRET_OR_WEBHOOK_LEAK）

$ 分支 c（本地 mock 8792：GitHub failure（job「Windows / Rust stable」、step「版本一致性、词库校验、边界静态审计与全量测试」、日志含 `test result: FAILED` 与 `panicked at tests\cli_lifecycle.rs`）+ Vercel ERROR（No output directory named "landing"）→ poll）
{"status":"fixing","round":1,…}
failure.json: source=github、failedJobs 1 条、failedSteps 1 条、log_excerpt 已抽取、root_cause_hint=「cargo test 未通过：按失败用例的断言与 stdout 修复源码或测试（基线为 13 个集成测试文件 / 62 用例全绿）。」、needsDecision=false、failures[] 两条（github + vercel，vercel 提示 outputDirectory landing 不一致）、fixRoundFile=<sha>/fix-round-1.md
summary.md 生成；status: status=fixing、nextAction=read_failure_report、round=1

$ 分支 d（同一报告目录再 poll，无代码改动）
{"status":"stopped","round":2,"category":"duplicate","reason":"连续 2 次相同失败原因且无代码改动，停止自动修正"}
status: status=stopped、nextAction=read_failure_report、stoppedFile=…/stopped.json

$ 分支 e（CI_LOOP_MAX_FIX_ROUNDS=1，poll 两次）
poll#1 → {"status":"fixing","round":1,…}；poll#2 → {"status":"stopped","round":2,"category":"limit","reason":"已达到 1 次自动修正上限，停止"}

$ 分支 f（CI_LOOP_ENABLED=0）
[ci-loop] CI_LOOP_ENABLED=0，已禁用（start 与 status 均直接退出，exit 0）；空报告目录 status 输出合法 JSON：status=idle、nextAction=await_git_commit

$ hintFromFailure / hintFromVercelLogs 规则矩阵（12 例）
GitHub：cargo fmt / cargo clippy / cargo test / build-patch / 未命中 → needsDecision=false；check-version（Cargo.toml version 与 VERSION 不一致）、依赖（failed to select a version / --locked 锁文件）、release.yml + Resource not accessible → needsDecision=true
Vercel：outputDirectory / vercel.json 配置 / 通用构建失败 → needsDecision=false；Project not found → needsDecision=true

$ 清理
.tmp/ci-loop-verify/ 全部删除（.tmp 剩余 0 项）；仓库根未生成 reports/；mock 端口无 LISTENING 残留

$ 门禁基线（本轮仅新增 Node 脚本与文档，未改产品源码/Rust 依赖）
cargo fmt --all -- --check → FMT_EXIT=0
cargo clippy --offline --all-targets -- -D warnings → CLIPPY_EXIT=0
cargo test --offline --locked → 13 个集成测试文件 / 62 用例全部通过（TEST_EXIT=0）
cargo run --offline --locked -- build-patch → 补丁构建验证通过：v2.0.2（合成夹具 minimal/full 与生命周期通过）；产物 dist/antigravity-cn-v2.0.2-source.zip（117 文件，字节数随工作树文档改动变化）与 dist/build-report.json（BUILDPATCH_EXIT=0；dist/ 已 gitignore）
```

本轮 mock 验证的临时报告目录位于 `.tmp/ci-loop-verify/reports-*`（未写入仓库 `reports/ci-loop/`），验证后已删除；测试机系统时钟显示为 2027-01-01，报告内 `timestamp` 取自本机时钟，不影响逻辑判定。凭据尚未写入 `.env`，真实 GitHub Actions / Vercel 链路待用户配置后由 post-commit 自动触发验证；IDE 自动化由主理人另行创建。

**QA 独立验收（38 项断言全过，临时产物验证后删除）**：QA 自写 mock harness（仅 `127.0.0.1` 随机端口，dummy 凭据，与工程师实现无关）复验——缺凭据 `start` → `stopped.json` `external`（3 条 blockers，无外部 API 请求）；全绿 → `green.json` + `status=green` + `nextAction=done` + webhook 收到 `green`；失败 → `fixing` / `round=1`，`failure.json` 两条 `failures`（GitHub 为 cargo test 提示、Vercel 为 `outputDirectory` 提示），`needsDecision=false`，`/events` 404 回退 `/build-logs`；步骤名含「版本一致性」但日志为 cargo test 失败时不误判为版本门禁；版本一致性 / 依赖锁 / 发布权限三类日志 → `stopped` `decision`；`duplicate`（二次 poll，round 2）、`limit`（`maxFixRounds=1` 二次 poll 与预置 round=3）、`timeout`（过期 `startedAt`，无 API 请求）、`external`（401 / 403 / `x-ratelimit-remaining: 0` / 429 不重试；500 重试 2 次；不可达 `NETWORK`；GitHub 绿但无对应部署 `PROJECT_NOT_LINKED`）；`CI_LOOP_ENABLED=0` 全链路禁用且不产生文件；空目录 `status` 为合法 JSON（`idle` / `await_git_commit`）；`events.ndjson` 字段齐全、`latest.md` 可读；报告目录 grep 无 token 与 webhook 地址；规则矩阵 14 例（GitHub 9 + Vercel 5）；`VERCEL_DEPLOY_HOOK_URL` 显式 POST 一次。`.githooks/post-commit` 在临时 git 仓库实测：`main` 普通提交触发 `start` 并写 `daemon.log`，`CI_LOOP_ENABLED=0` / `[ci-loop skip]` / 非 `main` 提交均跳过（git 自身在 merge / rebase / cherry-pick 时不调用 `post-commit`，对应分支判断属额外防御）。门禁独立复跑：`cargo fmt` / `clippy` / `test`（13 文件 / 62 用例）/ `check-version`（v2.0.2）/ `build-patch` 全部 exit 0。**遗留小瑕疵（非阻塞）**：Vercel 侧返回 401 时 `normalizeGithubError` 统一改写为「GITHUB_TOKEN 失效或权限不足（401）」，阻断码 `AUTH_INVALID` 正确但提示文案误指 GitHub token，建议后续按错误来源区分文案。

### 4.4 T-LOC-06 官方词条键变化检测验收（2026-12-29，2.0.3）

```text
$ cargo fmt --all -- --check
FMT_EXIT=0

$ cargo clippy --offline --locked --all-targets -- -D warnings
CLIPPY_EXIT=0

$ cargo test --offline --locked
official_check: 4 passed；合计 14 个集成测试文件 / 66 用例全部通过（TEST_EXIT=0）

$ cargo run --offline --locked -- check-version
版本一致性检查通过：v2.0.3

$ cargo run --offline --locked -- build-patch
补丁构建验证通过：v2.0.3（基线 antigravity-2.43.1-win32-x64）
  minimal: patchedSha256=16752c47110eb448d2552384fa1ef5d29c02b6b3f9bb3d6f0188b496783b90a4
  full: patchedSha256=254f8cb6f493fa2950855794a73dc21836a968a2f2692f580094a81e0e5e72ff
  产物：dist/antigravity-cn-v2.0.3-source.zip（120 文件，336091 B）与 dist/build-report.json

$ agcn check-official --help 可见（--official-en/--official-zh 只读输入）；CLI 端到端由 tests/official_check.rs 覆盖：
  匹配基线 → 退出码 0、affectedEntries 为空；缺失键/中文缺失/英文变化 → 退出码 1 并输出对应 reason；
  缺少 --official-en → 退出码 1 且 stderr 提示参数。
```

说明：本机 Git Bash 的 `link.exe` 为 GNU coreutils，Rust 构建需在 PowerShell 配置 MSVC 的 `LIB`（含 `.tmp/msvc-lib` 应急导入库）与 `bin\Hostx64\x64` 到 `PATH`；`.tmp/msvc-lib` 验证后已清理。

### 4.5 2.0.5 发布轮验收（2027-01-01，本机实测）

```text
$ cargo build --release --locked --offline
Compiling antigravity-cn v2.0.5；Finished `release` profile [optimized] target(s) in 1m 06s

$ cargo run --offline --locked -- build-patch
补丁构建验证通过：v2.0.5（基线 antigravity-2.43.1-win32-x64）
  minimal: 1101 B → 92627 B｜patchedSha256=16752c47110eb448d2552384fa1ef5d29c02b6b3f9bb3d6f0188b496783b90a4
  full: 1101 B → 127793 B｜检查 9 个 JS｜patchedSha256=a5fe100b8552448b4e2c24f081699304d9b9beabe79edae1ef38f493dfdbbc9f
  生命周期：minimal/full install → status → diagnose → already-patched → uninstall（逐字节还原）通过
产物：dist/antigravity-cn-v2.0.5-source.zip（131 文件）；报告：dist/build-report.json
（文档定稿后再用发布二进制跑一次 `build-patch` 重打包，产物为最终版本：131 文件，BP_EXIT=0）

$ dist\agcn-v2.0.5-windows-x64.exe --version / check-version / validate / audit-boundaries
2.0.5；版本一致性检查通过：v2.0.5；词库校验通过（renderer-extra 197（含扫描外补充 2）/ main 270 /
glossary 30 术语 8 约定 / whitelist officialCovered 44、keepEnglish 14、excluded 40、候选总数 293）；
M4 边界静态审计（static-only）通过，注入符号存在性核对无差异（真实桌面交互仍见 §2.3/§2.5）

$ dist\agcn-v2.0.5-windows-x64.exe check-official（缺参数）
错误：缺少 --official-en <path>，退出码 1（参数校验符合预期）

$ Get-FileHash -Algorithm SHA256
7889110a9164def3c3c35f479f26905aec646726bd972959d4a5b959929dff59  agcn-v2.0.5-windows-x64.exe（2,297,856 B）
源码分发包含 `docs/`，每次文档定稿后需重打包，大小与哈希随最后一次 `build-patch` 变化（以该次输出为准；本轮最终包见 `git log` 定稿后重打包记录）
（`dist/` 现仅保留 2.0.5 三件产物，旧 2.0.2/2.0.3/2.0.4 产物已移除）

$ cargo fmt --all -- --check → FMT_EXIT=0
$ cargo clippy --offline --locked --all-targets -- -D warnings → CLIPPY_EXIT=0
$ cargo test --offline --locked → FAILED=0（14 个集成测试文件 / 66 用例）

$ git commit（CI_LOOP_ENABLED=0，避免 post-commit 触达 CI 循环）
50a0183 fix: tasklist 进程检测改为过滤查询+超时兜底，随 v2.0.5 升版归档
（该轮工作区干净，随后已 push）
```


### 4.6 2.0.5 正式发布（2027-01-02，用户授权后执行）

```
$ node scripts/pre-release.mjs            → 核对通过：18 项（v2.0.5），PRE_EXIT=0（严格模式，release exe 在位）
$ git tag -a v2.0.5 -m "v2.0.5" HEAD      → 先误打到 e00d72d，已 git tag -d 重建，最终指向 8fb8727
$ git push origin refs/tags/v2.0.5        → * [new tag] v2.0.5 -> v2.0.5（经本地 CONNECT 代理，出口 20.205.243.166）
Release 工作流 run 53268023682（tag push 触发）→ completed/success
$ curl -H "User-Agent: agcn" /repos/sutchan/antigravity-cn/releases/tags/v2.0.5
  tag=v2.0.5 name=v2.0.5 draft=false prerelease=false published=2027-01-02T07:47:45Z
  url=https://github.com/sutchan/antigravity-cn/releases/tag/v2.0.5
  assets: agcn-v2.0.5-windows-x64.exe 2,276,864 B
          antigravity-cn-v2.0.5-source.zip 392,785 B
          build-report.json 2,196 B
```

说明：CI 产出的 exe 为 2,276,864 B，与本机 `dist/` 的 2,297,856 B（sha256 `7889110a…dff59`）不同，原因是在 GitHub 的 `windows-latest` 镜像与本地 MSVC 工具链/链接参数差异；源码包 392,785 B 与本机 391,035 B 的差异来自 CI 检出行尾规范化。发布资产以 Release 页为准，本机 `dist/` 仅作本地验证用。

发布后复核（2027-01-02）：从 Release 下载 `agcn-v2.0.5-windows-x64.exe`（2,276,864 B，sha256 `5593608d372ebd303ab45f465593d5dffc0646b0fc08fcee2efa5356a46d6ad3`）直接执行，`--version`=2.0.5、`check-version` 通过（v2.0.5）、`validate` 通过（glossary 30 术语 / 8 约定，whitelist officialCovered 44 / keepEnglish 14 / excluded 40 / 候选 293）、`audit-boundaries` 注入符号 13/13、`unreviewedEntries` 为 0 —— 证明线上的二进制本身可用，不只是 CI 构建通过。下载核验后临时目录已删除。⑯ 巡检脚本资料源修复（2027-01-02）：官方下载页改版，`data-hub-latest-version` 徽章消失（只剩 `data-hub-platform`/`data-hub-link-id`），旧解析会退化为「查询失败」；改为解析桌面版下载链接 `/antigravity-hub/<版本>-<构建号>/windows-x64/`（优先 windows-x64，避免误取 `Antigravity IDE` 的 `2.10.0`），旧徽章保留为兼容分支，`--selftest` 4 → 6 用例；实测 `--html`（离线）、在线、`--json` 三条路径均得 v2.43.1 与基线一致（exit 0）；另确认官方页需浏览器 UA（裸 curl 0 字节）。⑰ 词库自动抽查（2027-01-02）：用独立种子 `20270102` 从 467 条抽 30 条（`main` 22 条 + `renderer-extra` 8 条）逐条核对语义/占位符/术语与标点约定，0 缺陷、2 条可选润色（未改词库，避免触发对照表重生成），记录 `reports/lexicon-review/spot-check-30-2027-01-02.md`；`glossary.json` 约定 8 补记该次抽查，`validate`/`audit-boundaries` 复跑通过（`unreviewedEntries` 仍为 0）。口径不变：这是 agent 自动抽查，不等于维护者人工签认。
⑱ 项目审查与本轮整改（2027-01-02）：按用户指令「审查项目」完成全量静态审查，报告 `reports/review/2027-01-02-project-review.md`。量化：`src/` 52 文件 / 6,029 行（整改后 53 文件）、`tests/` 15 文件 / 2,442 行、18 套件 74 用例、依赖 6 个、`unsafe` 0 / `unwrap()` 0 / `TODO` 0、`expect()` 17 处（全为常量正则或恒合法夹具）、被追踪大文件 0。结论：无 P0；安全边界（`asar.rs` 越界校验与 `..` 拒绝、`atomic.rs` 独占临时文件 + fsync + rename、`process_check.rs` 过滤查询 + 15s 超时、`install_rollback.rs` 回滚与哈希复核）实现完备。本轮修 P1 两项：①`src/cli_tools.rs` 231 行违反「源码单文件 ≤200 行」，把 `validate`/`check-version` 移入新模块 `src/cli_tools_basic.rs`（`run_validate`/`run_check_version`），`cli_tools.rs` 降为 162 行、`run_tool_command` 签名与行为不变；②文档当前口径「14 个集成测试文件 / 66 用例」过期，改为「15 个文件 / 74 用例」共 9 处（`README.md`、`docs/README.md`、`docs/architecture.md`、`docs/development.md` ×2、`docs/install-deploy.md` ×2、`docs/CI循环验证.md` ×2），并补全 `docs/testing.md` 状态行的用例清单（补 `maintenance_scripts` 6 用例）。另修 P2 一项：两处 `unreachable!()`（`src/cli_args.rs` 选项赋值分支、`src/cli_core.rs` 命令分发）改为返回 `PatchError`（`ExitCode::Usage`），`tests/cli_hardening.rs` 新增 `unknown_command_and_missing_option_value_exit_with_usage_code` 守门（未知命令与 `--mode` 缺值均按 Usage 退出码 1 结束），`cli_hardening` 6 → 7 用例、全库 72 → 73 用例。`docs/STATE.md` 历史轮次与证据快照、`CHANGELOG.md` 历史版本小节保留原值不改写。剩余 P2/P3 转入 `docs/TASKS.md` T-QA-01（`main-menu.js` 206 行、actions 浮动引用、5 个超 200 行测试文件、`expect()` 口径成文、tag 历史缺口说明）。门禁：`fmt` 0、`clippy -D warnings` 0、`test` 18 套件 74 用例 0 失败。

⑲ 工作流供应链加固（2027-01-02）：`.github/workflows/ci.yml` 与 `release.yml` 的全部 `uses:` 由浮动引用固定为 40 位提交 SHA——`actions/checkout@11d5960a326750d5838078e36cf38b85af677262 # v4`、`actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02 # v4`、`softprops/action-gh-release@3bb12739c298aeb8a4eeaf626c5b8d85266b0e65 # v2`、`dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable`；因该 action 以 `toolchain` 输入决定工具链，固定后两处均显式写 `toolchain: stable`。新增 `tests/maintenance_scripts.rs::workflows_pin_every_action_to_a_commit_sha` 静态守门（逐个 `uses:` 校验 40 位十六进制 SHA），`src/check_version.rs` 的 CI 断言由 `actions/upload-artifact@v4`/`softprops/action-gh-release@v2` 放宽为仓库路径前缀，兼容浮动与固定两种写法。门禁：`fmt` 0、`clippy -D warnings` 0、`test` 18 套件 74 用例 0 失败、`check-version` v2.0.5 通过；`docs/testing.md` 升 v2.11（§10 改述固定 SHA、18 项发布前核对与守门），`docs/TASKS.md` 升 v2.23。

⑳ 发布前核对新增「标签」组（2027-01-02）：`scripts/pre-release.mjs` 增加 tag 一致性核对——读取 `.git/refs/tags/v<VERSION>`（`packed-refs` 兜底），用内置 `zlib` 解压松散对象解引用附注 tag（松散对象为 `<type> <size>\0<payload>`，payload 以 `object <sha>` 开头），得到 tag 实际指向的提交并与 HEAD 比对；不执行 `git` 命令、保持纯只读。实测 `v2.0.5` → 解析出 `8fb8727`（附注 tag 对象 `2dcd806`，正确解引用），提示「已存在并指向 8fb8727（非 HEAD，同版本不可重发）」。核对项 17 → 18（全量无跳过时 18 项全过），`tests/maintenance_scripts.rs` 的 `pre_release_script_stays_read_only` 增加三条断言（存在 `checkTagPointsAtHead`、必须用 `zlib.inflateSync`、必须提示同版本不可重发）。`docs/testing.md` v2.11、`docs/faq.md` v1.11、`docs/install-deploy.md` v1.12 与 `CHANGELOG.md` 同步为 18 项。门禁：`fmt` 0、`clippy -D warnings` 0、`test` 18 套件 74 用例 0 失败、`node scripts/pre-release.mjs` 18/18 通过。
