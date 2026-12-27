> 提交前请阅读 [贡献指南](CONTRIBUTING.md)、[行为准则](CODE_OF_CONDUCT.md) 与 [开发规范](../docs/development.md)；安全漏洞请勿通过公开 PR 提交，按 [安全策略](SECURITY.md) 报告。

## 变更摘要

<!-- 说明本 PR 改了什么、为什么改（关联 Issue/任务编号，如 T-M4-01） -->

- 
- 

## 变更类型

- [ ] 补丁工具 / 运行时注入代码
- [ ] 词库（`locales/zh-CN/`）
- [ ] 测试
- [ ] 文档 / 仓库页面
- [ ] 配置 / 构建脚本

## 验证记录

- [ ] `npm run check` 通过（当前基线 24 套件 / 71 用例；含 `npm run validate`、`npm run check:version` 与 `npm run check:boundaries`）
- [ ] `npm run build:patch` 通过（minimal/full 合成夹具构建校验与 CLI 生命周期验证）
- [ ] 涉及补丁/注入改动时，已在 `.tmp/` 沙箱副本完成安装、幂等与卸载还原验证
- [ ] 真实安装目录 `%LOCALAPPDATA%\Programs\antigravity` 与用户数据未被改动（前后 SHA-256 一致）
- [ ] 已同步相关文档头版本、`CHANGELOG.md`（未发布变更记入 `[Unreleased]`）与单一来源版本（当前版本 `1.0.3`，未获明确确认不升版）

## 安全红线确认

- [ ] 未提交临时文件（仅 `.tmp/`，已 gitignore）、未改 `.code-workspace`
- [ ] 未包含账号、Cookie、Token、密钥、官方程序文件或官方词条
- [ ] 未修改 `language_server.exe`、`Antigravity.exe` 或用户会话/项目数据
- [ ] 新增/修改源码保持中文注释与单文件 ≤200 行约定
