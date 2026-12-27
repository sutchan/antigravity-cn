# 获取支持（Support）

本项目为个人/社区维护的**非官方**项目，与 Google 无任何关联。支持范围仅限 **Windows 10/11 x64 + Antigravity `2.43.1`**（当前工具版本 `1.0.3` 正式版）。在使用或反馈前，建议先按本文档自查并阅读相关文档。

## 1. 先查阅文档

| 文档 | 内容 |
| --- | --- |
| [`docs/faq.md`](../docs/faq.md) | 常见问题：项目定位、原理、语言切换、首屏英文闪烁、更新重打、杀软与合规 |
| [`docs/install-deploy.md`](../docs/install-deploy.md) | CLI 命令与选项、安装/还原/重打流程、退出码、沙箱与发布流程 |
| [`docs/usage.md`](../docs/usage.md) | 日常使用、语言切换、自动更新后的处理、词库维护与诊断 |
| [`docs/glossary.md`](../docs/glossary.md) | 统一术语与界面译名 |
| [`docs/testing.md`](../docs/testing.md) | 测试范围、已验证记录与已知限制 |

## 2. 提交反馈前自查

1. 已完全退出 Antigravity（运行中写入会被拒绝，退出码 `11`）。
2. 系统为 Windows 10/11 x64，Antigravity 为 `2.43.1`，Node.js ≥20。
3. 运行只读诊断并检查结果（需要脚本读取时请重定向到 `.tmp/` 再查看）：

```bash
node patch/cli.mjs diagnose          # 环境、路径、基线、检测版本、锚点与运行中进程
node patch/cli.mjs diagnose --json   # 机器可读摘要（请先脱敏再附入反馈）
```

4. 搜索并确认现有 Issues 中没有相同问题。
5. 明确补丁模式（`minimal` / `full`）、复现步骤与期望/实际结果；界面文案问题请注明界面位置、英文原文与当前译文。

## 3. 反馈渠道

- **问题反馈（Bug）**：通过仓库的 Issue 模板提交（新建 Issue 时选择「问题反馈」），按模板填写补丁模式、Antigravity 版本、系统与 Node.js 版本、复现步骤、期望/实际结果及脱敏诊断信息。
- **功能建议**：新建 Issue 时选择「功能建议」模板。
- **词库纠错 / 术语建议**：可先开 Issue（附界面位置、英文原文与建议译文）或直接按 [`CONTRIBUTING.md`](CONTRIBUTING.md) 提交 PR。
- **安全漏洞**：**请勿公开提交 Issue 或 PR**，按 [`SECURITY.md`](SECURITY.md) 私密报告。
- 当前仓库未启用 GitHub Discussions，社区支持以 GitHub Issues 为主。

> **安全提醒**：任何渠道都不要提供账号、密码、Cookie、Token、密钥、验证码、完整个人路径或项目/会话内容。诊断与截图请脱敏。

## 4. 支持边界

**提供支持**：

- 当前版本补丁工具的安装、状态查看、诊断、重打与卸载还原问题；
- 补充词库的译文纠错、术语统一与缺口反馈；
- 文档、模板与已知限制的澄清。

**不提供支持**：

- Antigravity 本体功能、账号、登录、计费、官方服务或网络问题——请联系 Google 官方渠道；
- 账号破解、绕过授权/鉴权/计费、去限制类请求；
- 非支持版本（非 Windows 10/11 x64 或非 Antigravity `2.43.1`）、旧版 IDE 或 macOS/Linux 的即时适配（新版本适配需评估后另行发布）；
- 固定响应时限承诺：维护者为个人志愿者，处理时间可能延迟；包含最小复现与脱敏诊断的反馈会显著提高效率。

## 5. 参与与治理

- 想要贡献代码、词库或文档：见 [`CONTRIBUTING.md`](CONTRIBUTING.md)。
- 社区行为规范：见 [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)。
- 项目决策与维护者职责：见 [`GOVERNANCE.md`](GOVERNANCE.md)。
