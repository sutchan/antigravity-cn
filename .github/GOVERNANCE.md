# 项目治理（Governance）

## 1. 项目定位

- **antigravity-cn** 是面向 Windows 版 Google Antigravity `2.43.1` 的**非官方**简体中文汉化补丁工具与增量词库，与 Google 无任何关联，未获 Google 认可或授权。
- 分发仅通过 GitHub 仓库/Release（不含 Antigravity 官方程序文件与官方词条），不发布 npm 公共包。
- 代码与自译补充词库采用 [MIT 许可](../LICENSE)；官方程序文件与官方词条权利归 Google 所有，不适用本项目许可。

## 2. 角色与职责

- **维护者（项目所有者，当前为 [@sutchan](https://github.com/sutchan)）**：
  - 管理仓库设置、权限、发布与版本决策；
  - 评审并合并 Pull Request，维护分支与提交规范；
  - 维护版本适配基线与词库终审；
  - 响应安全报告、执行行为准则。
  - 所有权范围通过 [`.github/CODEOWNERS`](CODEOWNERS) 标注。
- **贡献者**：提交 Issue/PR、参与讨论与评审、改进词库与文档；贡献被合并后即成为项目的一部分。所有参与者须遵守 [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) 与 [`CONTRIBUTING.md`](CONTRIBUTING.md)。

## 3. 决策原则与流程

1. **以既有基线为准**：需求以 `docs/requirements.md` 为准，架构以 `docs/architecture.md` 为准，开发规范以 `docs/development.md` 为准，任务与交接状态见 `docs/TASKS.md` / `docs/STATE.md`，版本历史只记录在 `CHANGELOG.md`。
2. **常规变更**（缺陷修复、文档、词库、测试）：通过 Issue 或 PR 讨论，满足门禁与评审清单后由维护者合并。
3. **重大变更**（范围、兼容性、许可、分发渠道、安全红线、技术路线）：须先在 Issue 说明动机与备选方案，由维护者明确确认并在需求/任务/CHANGELOG 等单一事实来源登记结论后再实施；不得擅自扩大范围或引入第三方依赖。
4. **未拍板事项**：涉及范围取舍、是否发布、版本升级等事项，由维护者确认后执行，不在多处维护互相矛盾的口径。
5. **争议处理**：先基于事实、代码与文档讨论；无法达成一致时由维护者决定并公开说明理由。行为准则事件按 [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) 处理。

## 4. 版本与发布

- 当前版本为 `1.0.3`（2026-12-26；`1.0.2` 高危运行时修复、`1.0.1` 构建/发布工作流与首个正式版 `1.0.0` 已发布 GitHub Release）；后续版本升级、发布与支持政策变更由维护者确认后执行。
- 遵循语义化版本（SemVer）；版本号与变更记录按 `docs/development.md` §4 同步单一来源并记录于 `CHANGELOG.md`。
- 发布由维护者人工执行；仅发布本仓库自身代码、文档与自译词库，不包含任何 Antigravity 官方文件或官方词条。
- 维护者负责安全修复与发布物完整性；发布流程见 `docs/install-deploy.md`。

## 5. 支持与响应

- 本项目由个人/社区志愿者维护，不承诺固定响应时限或 SLA；支持范围见 [`SUPPORT.md`](SUPPORT.md)。
- 安全漏洞按 [`SECURITY.md`](SECURITY.md) 处理；行为准则举报与执行按 [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) 处理。

## 6. 治理文件变更

- 本文件以及 `CONTRIBUTING.md`、`CODE_OF_CONDUCT.md`、`SECURITY.md`、`SUPPORT.md`、`CODEOWNERS` 的变更通过 Pull Request 提出，经维护者审阅后合并；实质性变更在 `CHANGELOG.md` 的 `[Unreleased]` 登记。
- 本文件不替代任何适用法律、平台条款或第三方许可要求。
