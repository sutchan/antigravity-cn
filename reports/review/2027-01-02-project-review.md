# antigravity-cn 项目审查报告（2027-01-02）

审查对象：`E:\Github\antigravity-cn`，HEAD `a3f1235`，`VERSION` = `2.0.5`（已发布 GitHub Release v2.0.5）。
审查方式：静态通读 + 量化扫描（源码/测试规模、危险调用、依赖、工作流、文档口径一致性、运行时脚本），不使用 GUI、不改动 `.gemini`。

## 1. 量化基线

| 维度 | 实测 |
| --- | --- |
| 源码 | `src/` 52 文件 / 6,029 行（审查后 53 文件，最大源码文件 162 行） |
| 测试 | `tests/` 15 文件 / 2,442 行；`cargo test` 18 套件 / 73 用例全绿（整改后，`cli_hardening` 6 → 7） |
| 依赖 | 6 个：`serde`、`serde_json`(`preserve_order`)、`sha2`、`regex`、`flate2`(`rust_backend`)，无 serde 派生之外的宏依赖 |
| 危险调用 | `unsafe` 0、`unwrap()` 0、`TODO/FIXME` 0、`panic!`/`unreachable!` 2（整改后 0） |
| `expect()` | 17 处，全部为常量正则或“恒合法/恒成功”夹具（`audit.rs:35`、`check_version.rs:24`、`fixtures.rs:59/77`、`locale_validate_common.rs:19–50`、`logger.rs:92–156`、`manifest_validate.rs:11`） |
| 被追踪大文件 | 0（`.gitignore` 覆盖 `/target/`、`/dist/`、`.tmp/`、`/reports/ci-loop/`、`.env*`、`*.log`） |
| 工作流 | `ci.yml` 62 行（`contents: read`、`timeout-minutes: 20`、并发组 `ci-${{ github.ref }}` + cancel-in-progress）；`release.yml` 61 行（`contents: write`、timeout 25、并发组 release、cancel-in-progress false） |

## 2. 结论

**无阻断级（P0）问题。** 安全边界实现是本项目最强的一环：`src/asar.rs` 对 pickle 头、`str_len`、条目偏移全量越界检查并拒绝 `..`/空段/unpacked 条目；`src/atomic.rs` 独占临时文件 → `sync_all` → `rename` → 父目录 fsync，失败清理并重试 8 次；`src/process_check.rs` 按镜像名过滤 `tasklist` + 独立线程读输出 + 15 秒超时（`reason: tasklist-timeout`）；`src/install_rollback.rs` 有 backup/manifest 回滚与哈希复核。错误处理统一走 `PatchError`/`ExitCode`，用户可触发路径无 panic。

## 3. 已在本轮修复（P1）

1. **源码单文件超限**：`src/cli_tools.rs` 231 行，违反 `PROMPT.md:32` 与 `docs/development.md:118` 的「源码单文件 ≤200 行」硬规则。
   拆分：`validate`/`check-version` 两个纯输出型命令移入新模块 `src/cli_tools_basic.rs`（`run_validate`/`run_check_version`），`cli_tools.rs` 降为 **162 行**，`run_tool_command` 对外签名与行为不变（公开 API 未变）。
2. **文档当前口径过期（9 处）**：`README.md`、`docs/README.md`、`docs/architecture.md`、`docs/development.md`（2 处）、`docs/install-deploy.md`（2 处）、`docs/CI循环验证.md`（2 处）仍写「14 个集成测试文件 / 66 用例」，已改为 **15 个文件 / 73 用例**。
3. **测试状态表缺套件**：`docs/testing.md` 状态行的用例清单漏 `maintenance_scripts`（6 用例）且总数过期，已补全为 15 文件 / 73 用例。
   `docs/STATE.md`（历史轮次与证据快照各 2 处）与 `CHANGELOG.md`（`[2.0.5]`/`[2.0.4]` 历史条目）**保留原值**，不改写历史记录。

## 4. 未修复的建议项（P2/P3）

（原列「两处 `unreachable!()` 依赖上游校验」一项已在本轮修完：`src/cli_args.rs`、`src/cli_core.rs` 均改为返回 `PatchError`（`ExitCode::Usage`），并由 `tests/cli_hardening.rs` 新增用例守门。）

| 级别 | 项 | 现状与建议 |
| --- | --- | --- |
| P2 | `runtime/main-menu.js` 206 行 | 200 行规则只明文约束 Rust 源码，JS 侧属观察项；建议按菜单构建/事件绑定拆两个文件，避免继续膨胀 |
| P3 | 工作流 actions 浮动引用 | `actions/checkout@v4`、`dtolnay/rust-toolchain@stable`、`actions/upload-artifact@v4`、`softprops/action-gh-release@v2` 未固定提交 SHA；供应链加固时再切（`stable` 为浮动分支名，风险最高） |
| P3 | tag 历史不连续 | 现存 v1.0.0–v1.0.5、v2.0.2、v2.0.5；缺 v2.0.0/v2.0.1/v2.0.3/v2.0.4。**不可补打**（会指向落地页与 CHANGELOG 已删除的旧产物），建议在 `docs/install-deploy.md` 版本历史处显式说明缺口，或后续只维护连续递增 |
| P3 | 5 个测试文件 >200 行 | `full_build.rs` 331、`cli_lifecycle.rs` 321、`official_check.rs` 218、`cli_hardening.rs` 211、`cli_rollback.rs` 206；不受源码规则约束，可按用例域拆（参考 `jest-test-suite-split-colocated-helper` 经验） |
| P3 | `expect()` 白名单未成文 | 17 处均安全，但 `docs/development.md` 只禁 `unsafe` 未说明 `expect` 口径；建议补一句“仅允许常量正则与测试夹具，且须在注释标明恒成立理由” |

## 5. 门禁证据（本轮代码改动后）

```
cargo fmt --all -- --check                → 0
cargo clippy --locked --all-targets -- -D warnings → Finished（0 警告）
cargo test --locked                       → 18 套件 / 73 用例 0 失败
```

`agcn build-patch` 与 `node scripts/pre-release.mjs` 在提交前复跑（源码包因新增 `src/cli_tools_basic.rs` 与文档改动需重打包）。

## 6. 观察（非缺陷）

- 发布通道已闭环：`v2.0.5` Release 三资产齐全，下载后 exe 实跑 `--version`/`check-version`/`validate`/`audit-boundaries` 全通过（见 `docs/STATE.md` §4.6）。
- 官方版本巡检脚本已不依赖旧徽章，改为解析 `/antigravity-hub/<版本>-<构建号>/windows-x64/`，能区分 IDE 与桌面版，避免误取 `2.10.0`。
- 仍未验证的 10 项登录态/桌面交互验收集中在 `docs/manual-acceptance.md`，待填表 `reports/manual-acceptance/2027-01-02.md` 仍为「未验证」，不得推断通过。
