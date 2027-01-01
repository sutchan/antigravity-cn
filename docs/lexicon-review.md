# 词库人工终审对照表（T-M2-01）

> 状态口径：以 `reports/lexicon-review/` 最新生成的对照表为准（2027-01-01 起抽样 80 条已改标 `reviewed`，其余仍 `ai-reviewed`）；本文件是早期快照。

> 范围：kind=all，sample=15（0 表示全部），seed=20261226。审校流程见 `docs/glossary.md` 与 `docs/requirements.md` §10 第 4 条；
> 逐条确认后把对应条目 `status` 从 `ai-reviewed` 改为 `reviewed`，再运行 `agcn validate` 复核。

## 审校进度清单

- main.json：ai-reviewed 270
  - 模块 computer：2 条
  - 模块 deviceChooser：9 条
  - 模块 disconnected：14 条
  - 模块 ipc：5 条
  - 模块 main：13 条
  - 模块 menu：37 条
  - 模块 popup-security：23 条
  - 模块 remote：59 条
  - 模块 remote-error：34 条
  - 模块 splash：1 条
  - 模块 ssh-prompts：25 条
  - 模块 tray：17 条
  - 模块 updater：7 条
  - 模块 webauthn：4 条
  - 模块 webview：5 条
  - 模块 windowControls：3 条
  - 模块 wizard：7 条
  - 模块 wsl：5 条
- renderer-extra.json：ai-reviewed 197
- glossary.json：official 30

## 主进程词库（main.json）抽样 15 / 270 条

| 审校 | key | module | 英文 | 中文 | 说明 | 状态 |
| --- | --- | --- | --- | --- | --- | --- |
| [ ] | `deviceChooser.kind.usb` | deviceChooser | USB device | USB 设备 |  | ai-reviewed |
| [ ] | `tray.computer.stopAll` | tray | Stop all desktop agents | 停止所有桌面端智能体 |  | ai-reviewed |
| [ ] | `menu.edit.copy` | menu | Copy | 复制 |  | ai-reviewed |
| [ ] | `deviceChooser.kind.hid` | deviceChooser | HID device | HID 设备 |  | ai-reviewed |
| [ ] | `popup.security.certificate.validFrom` | popup-security | Valid from: {date} | 生效时间：{date} |  | ai-reviewed |
| [ ] | `main.error.binaryNotFound.title` | main | Binary not found | 未找到二进制文件 | dialog.showErrorBox 标题 | ai-reviewed |
| [ ] | `remote.error.stopFailed` | remote | Could not stop the SSH server | 无法停止 SSH 服务器 |  | ai-reviewed |
| [ ] | `disconnected.button.reconnect` | disconnected | Reconnect | 重新连接 | data: 页面按钮，保持 href/token 逻辑 | ai-reviewed |
| [ ] | `remote.configProblem.notOwnedOrWritable` | remote | {fileName} can be changed by others: it must be yours or root's, and not group- or world-writable. | {fileName} 可能被其他人更改：它必须归您或 root 所有，且不能对用户组或其他用户可写。 |  | ai-reviewed |
| [ ] | `ssh.prompt.title.signInTo` | ssh-prompts | Sign in to {who} | 登录到 {who} |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigBinary` | remote | it's a binary file | 它是二进制文件 |  | ai-reviewed |
| [ ] | `popup.security.certificate.issuedTo` | popup-security | Issued to: {name} | 颁发给：{name} |  | ai-reviewed |
| [ ] | `remote.status.invalidBinaryRemoved` | remote-error | Replacing an invalid server binary on {label}… | 正在替换 {label} 上的无效服务器二进制文件… |  | ai-reviewed |
| [ ] | `popup.edit.cut` | popup-security | Cut | 剪切 | 共享菜单 role 译文（同 menu.edit.cut） | ai-reviewed |
| [ ] | `computer.overlay.unnamed` | computer | unnamed | 未命名 | 空标签兜底 | ai-reviewed |

## 渲染层词库（renderer-extra.json）抽样 15 / 197 条

| 审校 | key / 英文 | 中文 | 位置 | 状态 |
| --- | --- | --- | --- | --- |
| [ ] | Open Blame in Code Search | 在代码搜索中打开 Blame | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Project 4K interface without developer tooling. | 不含开发者工具的 Project 4K 界面。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Cancel Render Page Failed | 取消渲染页面失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Cleared Count | 已清除数量 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Fork in New Workspace | 在新工作区中 Fork | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Write a comment... | 写一条评论… | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile) | Web（移动端） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Recent Files | 最近的文件 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Step Type | 步骤类型 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Cog Workspace | Cog 工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | This is a CitC workspace (Fig share) | 这是一个 CitC 工作区（Fig 共享） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | There was an error with your authentication. To log in, click | 您的身份验证出错。要登录，请点击 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Electron (Gemini App, Browser Enabled) | Electron（Gemini 应用，启用浏览器） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | ⚠️ Failed to render Mermaid diagram: | ⚠️ 渲染 Mermaid 图表失败： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, PWA) | Web（移动端，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |

## 术语表（glossary.json）抽样 15 / 30 条

| 审校 | 英文 | 中文 | 保留英文 | 说明 | 状态 |
| --- | --- | --- | --- | --- | --- |
| [ ] | Sandbox | 沙箱 | 否 | 与官方“Proceed in Sandbox → 在沙箱中继续”一致 | official |
| [ ] | Sidecar | Sidecar | 是 | 保留英文 | official |
| [ ] | Checkpoint | 检查点 | 否 | 官方术语 | official |
| [ ] | Browser Use | 浏览器使用 | 否 | 官方术语 | official |
| [ ] | Passkey | 通行密钥 | 否 | 官方无对应词条；采用常见中文译名 | official |
| [ ] | Settings | 设置 | 否 | 官方术语 | official |
| [ ] | Trajectory | 轨迹 | 否 | 官方术语 | official |
| [ ] | File Permissions | 文件权限 | 否 | 官方术语 | official |
| [ ] | Command | 命令 | 否 | 官方术语 | official |
| [ ] | Artifact | 产物 | 否 | 官方术语 | official |
| [ ] | Terminal | 终端 | 否 | 官方术语 | official |
| [ ] | Workflow | 工作流 | 否 | 官方术语 | official |
| [ ] | Prompt | 提示词 | 否 | 官方术语 | official |
| [ ] | Side Question | 支线提问 | 否 | 官方术语（官方另有“分支问题/侧边提问”变体，新译文统一“支线提问”） | official |
| [ ] | Orchestrator | 编排器 | 否 | 官方部分词条保留 Orchestrator；独立入口统一“编排器” | official |

