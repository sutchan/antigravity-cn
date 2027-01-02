# 任务清单（TASKS）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/TASKS.md` |
| 版本 | v2.23 |
| 日期 | 2027-01-01 |
| 状态 | 现行（唯一任务清单；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/STATE.md`、`docs/requirements.md`、`docs/testing.md` |

本文件只保留未完成与受阻项。已完成阶段（M0～M4 核心）与各版本交付物见 `CHANGELOG.md`、`docs/requirements.md` §8 与 `docs/testing.md`，不在本文件重复维护。v2.0.0（Rust 重构版）、v2.0.1（审查修复与模块拆分）、v2.0.2（沙箱复验证据回填与发布产物重建）、v2.0.3（T-LOC-06 官方词条键变化检测）、v2.0.4（全量代码审查修复）与 v2.0.5（进程检测健壮性修复 + 官方词条真实语料核对，当前版本）已交付：单一二进制 `agcn`、15 个 Rust 集成测试文件 / 72 用例、文档/CI/落地页同步，详见 `CHANGELOG.md` [2.0.3]/[2.0.2]/[2.0.1]/[2.0.0] 与 `docs/STATE.md`。2026-12-29 另落地「CI 循环验证」工程机制（`scripts/ci-loop.mjs`、`scripts/ci-loop/*.mjs`、`scripts/ci-loop.config.json`、`.githooks/post-commit`、`docs/CI循环验证.md`，不新增本文任务条目、不升版本号，见 `CHANGELOG.md [Unreleased]` 与 `docs/STATE.md` §4.3）。2027-01-01 另：词库终审（T-M2-01）完成——40 条抽样复核（`seed=20270101`）+ 467 条全量复核零缺陷，词条 `status` 全部改为 `reviewed`（`validate` 通过、`unreviewedEntries` 归零），`tests/lexicon_tools.rs` 断言同步（`reviewed` 270/197、`ai-reviewed` 归零），对照表重生成；口径见 `locales/zh-CN/glossary.json` 约定 8，人工逐条抽查尚未执行。另修复「`tasklist.exe` 卡死导致 `install` 无限挂起」（`src/process_check.rs` 改为按镜像名过滤查询 + 15 秒超时兜底、退出码 13、零写入，并已在沙箱复跑全生命周期），随 `2.0.5` 升版归档（见 `CHANGELOG.md [2.0.5] Fixed`）。

## 1. 未完成且未被阻塞（按执行顺序）

| 编号 | 任务 | 关联 | 验收方式 |
| --- | --- | --- | --- |
| T-M4-01 | 真实应用端到端回归与手工验收（剩余人工边界）：`agcn audit-boundaries` 已完成 8 类系统 UI 词库覆盖与 13 项注入符号的静态审计；`minimal` 与 `full` 真实应用隔离沙箱回归已完成（`docs/testing.md` §2.1～§2.4）；1.0.5 已补齐故障注入（T-SAFE-01 通过；T-SAFE-04 变体通过，该轮真实 `zh-CN.json` 请求失败未取得有效证据，已于 2.0.1 周期复验通过，§2.8）、网络抓包与存储核对（T-SAFE-02 通过）及真实引导页运行时 DOM 抽样 19/19（T-DOM-05/06 引导页段，§2.7）。剩余需登录态或桌面交互的项：T-I18N-02/03/04（设置页语言切换/横幅交互/`agy.locale`）、T-SHELL-01～04/06/07（真实系统对话框、托盘点击、系统通知、SSH/远程/设备授权/计算机使用问答）、T-MENU-03 真实 WSL 菜单项（2027-01-02 复核：本机 `wsl.exe` 已可执行，此前「安全策略阻止」的结论不再成立，但 `wsl -l -v` 返回无已安装发行版，菜单项无真实呈现条件，仍需装一个发行版后复验）、T-DOM-05/06 聊天区与已登录主界面抽样。已闭环（2026-12-29，§2.8）：T-MENU-04 主进程菜单钩子抛错降级（`v4-menu-fault.asar` 真实应用沙箱，三钩子均抛错 → 官方英文菜单保留、无异常无白屏）与 T-SAFE-04 真实 `zh-CN.json` 请求失败低负载复验（Fetch 拦截 → 自动回退官方 `en.json`，主进程菜单仍中文）；两项在 `docs/testing.md` §2.8 记为已验证；T-SAFE-05 全量哈希对比已于 2027-01-01 在隔离副本完成（§2.9：沙箱 458 文件卸载前后逐字节一致，真实安装目录 458 文件与真实 `.gemini` 28,485 文件前后 SHA-256 完全一致），记为已验证。2027-01-01 本轮：沙箱 `agcn install` 因本机 `tasklist.exe` 全量枚举卡死而挂起 >5 分钟，已修复为「按镜像名过滤查询 + 15 秒超时兜底（退出码 13、零写入）」，并已用修复后的构建在同一沙箱复跑 `diagnose → install --mode full → status → 重复 install（already-patched）→ uninstall（restored）→ 再次 uninstall（14）` 全链路通过，`app.asar` 逐字节还原；该轮**未重复全量哈希对比**，T-SAFE-05 仍以 §2.9 为有效证据；同轮在隔离沙箱启动真实 2.43.1 取得官方语料并完成 `check-official` 真实数据核对（§2.10），仍然受阻的登录态/桌面交互项未变化；2027-01-01 用户明确本轮先不做该批验收 → 这些项继续按「未验证」记录，不推断为通过 | `docs/requirements.md` §7，`docs/testing.md` §2.3/§2.4/§2.7/§2.8/§2.9/§2.10/§6～§8，逐项步骤与判据见 `docs/manual-acceptance.md` | 继续在隔离副本逐项记录命令输出/哈希/CDP 断言/截图；真实安装目录与用户数据哈希前后一致 |
| T-M5-01 | 持续维护：跟随 Antigravity 新版本维护词库、适配清单与注入锚点（2027-01-01 已建立 2.43.1 维护基线：真实官方 `en.json`/`zh-CN.json` 各 7,577 键，`agcn check-official` 对 44 项 / 89 个消息 ID 核对无变化；`newlyCovered` 唯一提示 `Delete` 经核对官方无 `Delete `（尾空格）形态，判定保留 `renderer-extra` 兜底；沙箱实例自动更新检查回报 2.43.1 已是当前最新，暂无新版本可跟随，见 `docs/testing.md` §2.10；2027-01-01 新增只读巡检脚本 `scripts/check-official-version.mjs`（读 `manifests/baseline-*.json` 基线 vs 官方下载页 `data-hub-latest-version`，退出码 0/1/2 区分一致/有新版/查询失败），实测官方最新仍为 v2.43.1、无需跟随，见 §2.11） | FR-10 | 新版本沙箱重打与回归通过 |
| T-QA-01 | 2027-01-02 项目审查后剩余整改项（P2/P3）：①`runtime/main-menu.js` 206 行按模板翻译/菜单补丁拆分（新增 runtime 文件需同步 `src/locale.rs` 内嵌、`inject_patch.rs` 注入清单、`install_validate.rs` FULL_FILES、`build_patch_source.rs` 打包规则与 `audit_const.rs`，改动面大于收益，暂记为观察项；200 行硬规则按 `docs/development.md` §5 仅约束 `src/*.rs`）；②5 个超 200 行测试文件按用例域拆分（`full_build.rs` 331、`cli_lifecycle.rs` 321、`official_check.rs` 218、`cli_hardening.rs` 233、`cli_rollback.rs` 206）。已完成（2027-01-02）：两处 `unreachable!()` 改 `PatchError`/`ExitCode::Usage` 返回并由 `tests/cli_hardening.rs` 守门；两项工作流全部 `uses:` 固定到 40 位提交 SHA 并由 `tests/maintenance_scripts.rs::workflows_pin_every_action_to_a_commit_sha` 守门（`check_version.rs` 断言随之放宽为 `actions/upload-artifact@`、`softprops/action-gh-release@` 前缀匹配）；`docs/development.md` 补 `expect()` 口径与「match 兜底不得 panic」约定；`docs/faq.md` Q23 说明 tag 历史缺口（v2.0.0/v2.0.1/v2.0.3/v2.0.4 不补打）。审查报告见 `reports/review/2027-01-02-project-review.md` | `PROMPT.md`、`docs/development.md` §文件规模 | 每项改动后全量门禁 + 文档同步；actions 固定后 CI 仍全绿 |

## 2. 受阻（需用户决策或外部条件）

暂无。原 `T-M2-01`（词库终审）已于 2027-01-01 完成：40 条抽样复核 + 467 条全量复核，词条状态全部由 `ai-reviewed` 改为 `reviewed`（`agcn validate` 通过、`audit-boundaries` 的 `unreviewedEntries` 归零），复核记录见 `reports/lexicon-review/sample-40-verdicts.md`、`full-review-verdicts.md`，口径写入 `locales/zh-CN/glossary.json` 约定 8；2027-01-02 另做独立种子 30 条自动抽查（0 缺陷，见 `reports/lexicon-review/spot-check-30-2027-01-02.md`）；维护者人工逐条抽查仍未执行，如需补做按对照表抽检后单独回退个别条目。

## 3. 待确认决策（暂停并弹窗，不写死口径）

已确认（见 `docs/requirements.md` §0 与 §10）：许可 MIT；仅通过 GitHub 仓库/Release 分发（不发布 npm）；支持政策仅 Windows 10/11 x64 + Antigravity 2.43.1；工具形态维持 CLI，不提供图形界面也不提供 `.cmd`/`.ps1` 包装脚本（§10 第 1 条）；不提供守护模式，更新后用户手动重跑 `install`，已有 `repatch-after-update` 检测与提示（第 3 条）；词库人工终审采用「抽查确认后统一改标 `reviewed`」流程（第 4 条）；当前版本 `2.0.5`（首个正式版本 `1.0.0` 于 2026-12-26 发布）。

仍待确认：无（工具形态、守护模式、词库终审流程三项已于 2026-12-28 确认）；`T-M2-01` 待用户抽查确认（§2）；`T-LOC-06`（官方 `zh-CN.json` 键变化检测）已于 2026-12-29 随 2.0.3 实现并经 `tests/official_check.rs` 验证，见 `docs/testing.md` §6.1。
