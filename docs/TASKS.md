# 任务清单（TASKS）

| 项目 | 内容 |
| --- | --- |
| 文档路径 | `docs/TASKS.md` |
| 版本 | v2.16 |
| 日期 | 2027-01-01 |
| 状态 | 现行（唯一任务清单；执行规则见 `PROMPT.md`） |
| 关联文档 | `PROMPT.md`、`docs/STATE.md`、`docs/requirements.md`、`docs/testing.md` |

本文件只保留未完成与受阻项。已完成阶段（M0～M4 核心）与各版本交付物见 `CHANGELOG.md`、`docs/requirements.md` §8 与 `docs/testing.md`，不在本文件重复维护。v2.0.0（Rust 重构版）、v2.0.1（审查修复与模块拆分）、v2.0.2（沙箱复验证据回填与发布产物重建）、v2.0.3（T-LOC-06 官方词条键变化检测）、v2.0.4（全量代码审查修复）与 v2.0.5（进程检测健壮性修复 + 官方词条真实语料核对，当前版本）已交付：单一二进制 `agcn`、14 个 Rust 集成测试文件 / 66 用例、文档/CI/落地页同步，详见 `CHANGELOG.md` [2.0.3]/[2.0.2]/[2.0.1]/[2.0.0] 与 `docs/STATE.md`。2026-12-29 另落地「CI 循环验证」工程机制（`scripts/ci-loop.mjs`、`scripts/ci-loop/*.mjs`、`scripts/ci-loop.config.json`、`.githooks/post-commit`、`docs/CI循环验证.md`，不新增本文任务条目、不升版本号，见 `CHANGELOG.md [Unreleased]` 与 `docs/STATE.md` §4.3）。2027-01-01 另修复「`tasklist.exe` 卡死导致 `install` 无限挂起」（`src/process_check.rs` 改为按镜像名过滤查询 + 15 秒超时兜底、退出码 13、零写入，并已在沙箱复跑全生命周期），随 `2.0.5` 升版归档（见 `CHANGELOG.md [2.0.5] Fixed`）。

## 1. 未完成且未被阻塞（按执行顺序）

| 编号 | 任务 | 关联 | 验收方式 |
| --- | --- | --- | --- |
| T-M4-01 | 真实应用端到端回归与手工验收（剩余人工边界）：`agcn audit-boundaries` 已完成 8 类系统 UI 词库覆盖与 13 项注入符号的静态审计；`minimal` 与 `full` 真实应用隔离沙箱回归已完成（`docs/testing.md` §2.1～§2.4）；1.0.5 已补齐故障注入（T-SAFE-01 通过；T-SAFE-04 变体通过，该轮真实 `zh-CN.json` 请求失败未取得有效证据，已于 2.0.1 周期复验通过，§2.8）、网络抓包与存储核对（T-SAFE-02 通过）及真实引导页运行时 DOM 抽样 19/19（T-DOM-05/06 引导页段，§2.7）。剩余需登录态或桌面交互的项：T-I18N-02/03/04（设置页语言切换/横幅交互/`agy.locale`）、T-SHELL-01～04/06/07（真实系统对话框、托盘点击、系统通知、SSH/远程/设备授权/计算机使用问答）、T-MENU-03 真实 WSL 菜单项（本机安全策略阻止 `wsl.exe`）、T-DOM-05/06 聊天区与已登录主界面抽样。已闭环（2026-12-29，§2.8）：T-MENU-04 主进程菜单钩子抛错降级（`v4-menu-fault.asar` 真实应用沙箱，三钩子均抛错 → 官方英文菜单保留、无异常无白屏）与 T-SAFE-04 真实 `zh-CN.json` 请求失败低负载复验（Fetch 拦截 → 自动回退官方 `en.json`，主进程菜单仍中文）；两项在 `docs/testing.md` §2.8 记为已验证；T-SAFE-05 全量哈希对比已于 2027-01-01 在隔离副本完成（§2.9：沙箱 458 文件卸载前后逐字节一致，真实安装目录 458 文件与真实 `.gemini` 28,485 文件前后 SHA-256 完全一致），记为已验证。2027-01-01 本轮：沙箱 `agcn install` 因本机 `tasklist.exe` 全量枚举卡死而挂起 >5 分钟，已修复为「按镜像名过滤查询 + 15 秒超时兜底（退出码 13、零写入）」，并已用修复后的构建在同一沙箱复跑 `diagnose → install --mode full → status → 重复 install（already-patched）→ uninstall（restored）→ 再次 uninstall（14）` 全链路通过，`app.asar` 逐字节还原；该轮**未重复全量哈希对比**，T-SAFE-05 仍以 §2.9 为有效证据；同轮在隔离沙箱启动真实 2.43.1 取得官方语料并完成 `check-official` 真实数据核对（§2.10），仍然受阻的登录态/桌面交互项未变化；2027-01-01 用户明确本轮先不做该批验收 → 这些项继续按「未验证」记录，不推断为通过 | `docs/requirements.md` §7，`docs/testing.md` §2.3/§2.4/§2.7/§2.8/§2.9/§2.10/§6～§8 | 继续在隔离副本逐项记录命令输出/哈希/CDP 断言/截图；真实安装目录与用户数据哈希前后一致 |
| T-M5-01 | 持续维护：跟随 Antigravity 新版本维护词库、适配清单与注入锚点（2027-01-01 已建立 2.43.1 维护基线：真实官方 `en.json`/`zh-CN.json` 各 7,577 键，`agcn check-official` 对 44 项 / 89 个消息 ID 核对无变化；`newlyCovered` 唯一提示 `Delete` 经核对官方无 `Delete `（尾空格）形态，判定保留 `renderer-extra` 兜底；沙箱实例自动更新检查回报 2.43.1 已是当前最新，暂无新版本可跟随，见 `docs/testing.md` §2.10） | FR-10 | 新版本沙箱重打与回归通过 |

## 2. 受阻（需用户决策或外部条件）

| 编号 | 任务 | 阻塞原因 | 所需决策 |
| --- | --- | --- | --- |
| T-M2-01 | 词库人工终审：`locales/zh-CN/` 词条当前 **80 条 `reviewed`、387 条 `ai-reviewed`**（`main.json` 40 / 270、`renderer-extra.json` 40 / 197） | 流程已确认（抽查确认后按范围改标 `reviewed`）；对照表已生成并于 2027-01-01 按 `sample=40 seed=20270101` 复核：结论见 `reports/lexicon-review/sample-40-verdicts.md`（`main.json` 40/40、`renderer-extra.json` 40/40 通过，4 条润色候选未改译文）；当日经用户「继续」授权，已把抽样命中的 80 条 `status` 改为 `reviewed`（`agcn validate` 通过；`tests/lexicon_tools.rs` 四处状态断言同步 230/157/387），两份对照表重新生成（`lexicon-review-full.md`、`lexicon-review-sample-40.md` 状态列已显示改标结果）。**剩余 387 条已于 2027-01-01 完成全量初核**（`reports/lexicon-review/full-review-verdicts.md`：逐条通读 + 机器规则扫描，零缺陷；3 处标点告警均源于源文本换行分段；另记 2 项口径待定：`Docs, Sheets, Slides, and folders` 的保留英文选择、`You can change this in` 片段是否该补冒号），本轮未改标；`reviewed` 当前口径为「按可复现抽样复核通过」，非全量人工逐条 | 人工签认 `reviewed` 口径后一次性改标剩余 387 条（执行清单见 `full-review-verdicts.md` 末节），或按抽样继续改标（`docs/requirements.md` §0 与 §10 第 4 条） |

## 3. 待确认决策（暂停并弹窗，不写死口径）

已确认（见 `docs/requirements.md` §0 与 §10）：许可 MIT；仅通过 GitHub 仓库/Release 分发（不发布 npm）；支持政策仅 Windows 10/11 x64 + Antigravity 2.43.1；工具形态维持 CLI，不提供图形界面也不提供 `.cmd`/`.ps1` 包装脚本（§10 第 1 条）；不提供守护模式，更新后用户手动重跑 `install`，已有 `repatch-after-update` 检测与提示（第 3 条）；词库人工终审采用「抽查确认后统一改标 `reviewed`」流程（第 4 条）；当前版本 `2.0.5`（首个正式版本 `1.0.0` 于 2026-12-26 发布）。

仍待确认：无（工具形态、守护模式、词库终审流程三项已于 2026-12-28 确认）；`T-M2-01` 待用户抽查确认（§2）；`T-LOC-06`（官方 `zh-CN.json` 键变化检测）已于 2026-12-29 随 2.0.3 实现并经 `tests/official_check.rs` 验证，见 `docs/testing.md` §6.1。
