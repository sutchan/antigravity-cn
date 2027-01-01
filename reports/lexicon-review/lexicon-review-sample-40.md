# 词库人工终审对照表（T-M2-01）

> 范围：kind=all，sample=40（0 表示全部），seed=20270101。审校流程见 `docs/glossary.md` 与 `docs/requirements.md` §10 第 4 条；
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

## 主进程词库（main.json）抽样 40 / 270 条

| 审校 | key | module | 英文 | 中文 | 说明 | 状态 |
| --- | --- | --- | --- | --- | --- | --- |
| [ ] | `tray.agents.one` | tray | {count} agent running | {count} 个智能体运行中 | 源按 count===1 分支；中文单复数同形 | ai-reviewed |
| [ ] | `remote.status.downloading` | remote-error | Downloading the Antigravity server on {label}… | 正在下载 {label} 上的 Antigravity 服务器… |  | ai-reviewed |
| [ ] | `remote.signIn.title` | remote | Sign in | 登录 |  | ai-reviewed |
| [ ] | `windowControls.close` | windowControls | Close | 关闭 | aria-label/title | ai-reviewed |
| [ ] | `disconnected.button.stop` | disconnected | Stop Server | 停止服务器 |  | ai-reviewed |
| [ ] | `remote.signIn.finish.message` | remote | Finish this sign-in on {label}? | 要在 {label} 上完成此登录吗？ |  | ai-reviewed |
| [ ] | `tray.computer.stopAll` | tray | Stop all desktop agents | 停止所有桌面端智能体 |  | ai-reviewed |
| [ ] | `disconnected.heading.disconnected` | disconnected | Disconnected from {host} | 已断开与 {host} 的连接 |  | ai-reviewed |
| [ ] | `deviceChooser.unknownDevice` | deviceChooser | Unknown device | 未知设备 | 设备名缺失时的兜底 | ai-reviewed |
| [ ] | `ssh.prompt.title.verificationCode` | ssh-prompts | Verification code for {who} | {who} 的验证码 |  | ai-reviewed |
| [ ] | `menu.file.connectWsl` | menu | Connect to WSL | 连接到 WSL | 异步追加到 File 菜单 | ai-reviewed |
| [ ] | `disconnected.title.disconnected` | disconnected | Disconnected | 已断开连接 |  | ai-reviewed |
| [ ] | `remote.error.unknown` | remote-error | Couldn't connect to the SSH host. Try ssh to it in a terminal, and see the Antigravity log for details. | 无法连接到 SSH 主机。请在终端中尝试 ssh 连接，并查看 Antigravity 日志了解详情。 |  | ai-reviewed |
| [ ] | `remote.error.connectionFailedDetail` | remote-error | Couldn't connect to the SSH host. Check its name, your network and ssh config (e.g. a ProxyCommand), and that ssh to it works in a terminal. | 无法连接到 SSH 主机。请检查主机名、网络和 SSH 配置（例如 ProxyCommand），并确认在终端中执行 ssh 能正常连接。 | 源在 prompts==="no" 时追加 " without a prompt"，M3 组合时补充“且无法应答提示” | ai-reviewed |
| [ ] | `tray.agents.other` | tray | {count} agents running | {count} 个智能体运行中 | 中文单复数同形 | ai-reviewed |
| [ ] | `menu.view.toggleDevTools` | menu | Toggle Developer Tools | 切换开发者工具 |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigBinary` | remote | it's a binary file | 它是二进制文件 |  | ai-reviewed |
| [ ] | `popup.security.certificate.details` | popup-security | Certificate details | 证书详情 |  | ai-reviewed |
| [ ] | `menu.window.zoom` | menu | Zoom | 缩放 | Window 菜单窗口缩放项 | ai-reviewed |
| [ ] | `ssh.prompt.dialog.no` | ssh-prompts | No | 否 |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigKey` | remote | it holds a key or certificate | 其中包含密钥或证书 |  | ai-reviewed |
| [ ] | `tray.computer.notification.needsConfirmation` | tray | An agent needs your confirmation | 智能体需要您的确认 |  | ai-reviewed |
| [ ] | `wsl.error.folderBelongsToOther` | wsl | This folder belongs to the WSL distro "{folderDistro}", but this window is connected to "{activeDistro}". | 此文件夹属于 WSL 发行版“{folderDistro}”，但当前窗口连接的是“{activeDistro}”。 |  | ai-reviewed |
| [ ] | `menu.window.bringAllToFront` | menu | Bring All to Front | 前置全部窗口 | macOS 模板项 | ai-reviewed |
| [ ] | `menu.edit` | menu | Edit | 编辑 | 顶层菜单 | ai-reviewed |
| [ ] | `disconnected.button.reconnect` | disconnected | Reconnect | 重新连接 | data: 页面按钮，保持 href/token 逻辑 | ai-reviewed |
| [ ] | `remote.error.signInFailed` | remote | Sign-in failed | 登录失败 |  | ai-reviewed |
| [ ] | `ssh.prompt.title.addKeyToAgent` | ssh-prompts | Add {key} to ssh-agent? | 将 {key} 添加到 ssh-agent？ |  | ai-reviewed |
| [ ] | `menu.file.checkForUpdates` | menu | Check for Updates | 检查更新 | macOS 应用菜单项 | ai-reviewed |
| [ ] | `ssh.prompt.confirmNewPassword` | ssh-prompts | Confirm new password | 确认新密码 |  | ai-reviewed |
| [ ] | `remote.error.windowStopped` | remote | The window stopped unexpectedly ({reason}). | 窗口意外停止（{reason}）。 |  | ai-reviewed |
| [ ] | `popup.security.secureTitle` | popup-security | Connection is secure | 连接安全 |  | ai-reviewed |
| [ ] | `wizard.settingUp` | wizard | Setting up… | 正在设置… |  | ai-reviewed |
| [ ] | `provisionSplash.settingUpWsl` | splash | Setting up WSL: {distro} | 正在设置 WSL：{distro} |  | ai-reviewed |
| [ ] | `remote.signIn.detail` | remote | Continue only if you just chose to sign in with your organization in this window. {label} will get access to your organization's Google Cloud account.  | 仅当您刚刚选择在此窗口中使用组织账号登录时才继续。{label} 将获得对您的组织的 Google Cloud 账号的访问权限。  | 源由 3 个相邻字符串与换行拼接，词条按整句归一 | ai-reviewed |
| [ ] | `deviceChooser.select` | deviceChooser | Select a device: | 选择设备： |  | ai-reviewed |
| [ ] | `remote.configProblem.cannotBeConfig` | remote | {fileName} can't be the SSH config file | {fileName} 不能作为 SSH 配置文件 |  | ai-reviewed |
| [ ] | `wizard.welcome.body` | wizard | Antigravity has been redesigned to put agents first with new capabilities. If you'd still like a code editor, you can download it as a separate app named <b>Antigravity IDE</b>. | Antigravity 经过重新设计，以智能体为核心并带来全新功能。如果您仍需要代码编辑器，可以下载名为 <b>Antigravity IDE</b> 的独立应用。 | 保留 <b> 标签 | ai-reviewed |
| [ ] | `menu.help` | menu | Help | 帮助 | 顶层菜单 | ai-reviewed |
| [ ] | `tray.tooltip.format` | tray | {base} ({title}) | {base}（{title}） | 中文使用全角括号；title 为智能体数量状态 | ai-reviewed |

## 渲染层词库（renderer-extra.json）抽样 40 / 197 条

| 审校 | key / 英文 | 中文 | 位置 | 状态 |
| --- | --- | --- | --- | --- |
| [ ] | Agent name | 智能体名称 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | e.g. Release helper | 例如：发布助手 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to load resources | 加载资源失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Copy Trajectory ID | 复制轨迹 ID | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | CitC Clone | CitC 克隆 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Connected Google Drive and GitHub resources | 已连接的 Google Drive 和 GitHub 资源 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Could not create Cog workspace | 无法创建 Cog 工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Last 7 days | 最近 7 天 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Your Dynatrace environment URL | 您的 Dynatrace 环境 URL | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, PWA) | Web（桌面端，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (remote agents) | 扩展程序（远程智能体） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Clear Search | 清除搜索 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Electron (Desktop) | Electron（桌面端） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Orchestrator | 编排器 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Determines the markup language of the output. | 确定输出的标记语言。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | For corp passwords (such as | 对于公司密码（例如 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | ⚠️ Failed to render Mermaid diagram: | ⚠️ 渲染 Mermaid 图表失败： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Recent Files | 最近的文件 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Fork in New Workspace | 在新工作区中 Fork | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (remote agents, enterprise) | 扩展程序（远程智能体，企业） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Administrator access (UAC) | 管理员访问权限 (UAC) | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Password Prompt Blocked | 密码提示已被拦截 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Stream error | 流错误 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Allow Next Non-Corp Prompt | 允许下一个非公司密码提示 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Canvas page · display only | 画布页面 · 仅供显示 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Prohibited Use Policy | 禁止使用政策 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Telemetry is disabled for enterprise and Google Cloud plans. | 企业版和 Google Cloud 方案已停用遥测。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, remote agents, enterprise) | Web（桌面端，远程智能体，企业） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Render display math in leqno style (left-justified tags). | 以 leqno 样式（左对齐标签）渲染独立数学公式。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Current parameter: | 当前参数： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Avoid uploading highly sensitive data and verify actions taken by your agent. Make sure you have the | 避免上传高度敏感的数据，并核实智能体执行的操作。请确保您已 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Close new agents popover | 关闭新建智能体弹出层 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Create workspace | 创建工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Not Found | 未找到 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Customize your setup | 自定义您的设置 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (Cider, remote agents) | 扩展程序（Cider，远程智能体） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Go to | 前往 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Use full VCS clones for Best of N | 为 Best of N 使用完整 VCS 克隆 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Show all ( | 显示全部（ | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Refresh gcert Credentials | 刷新 gcert 凭据 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |

## 术语表（glossary.json）抽样 30 / 30 条

| 审校 | 英文 | 中文 | 保留英文 | 说明 | 状态 |
| --- | --- | --- | --- | --- | --- |
| [ ] | Agent | 智能体 | 否 | 官方术语 | official |
| [ ] | Artifact | 产物 | 否 | 官方术语 | official |
| [ ] | Browser | 浏览器 | 否 | 官方术语 | official |
| [ ] | Browser Use | 浏览器使用 | 否 | 官方术语 | official |
| [ ] | Checkpoint | 检查点 | 否 | 官方术语 | official |
| [ ] | Command | 命令 | 否 | 官方术语 | official |
| [ ] | Computer Use | 计算机使用 | 否 | 官方术语 | official |
| [ ] | Conversation | 对话 | 否 | 官方术语 | official |
| [ ] | Coordinator | 协调器 | 否 | 官方术语，如 Coordinator settings → 协调器设置 | official |
| [ ] | Credits | 点数 | 否 | 官方术语（AI credits → AI 点数，Model Credits → 模型点数） | official |
| [ ] | Extension | 扩展 | 否 | 需求术语表作“扩展”；界面组合词按官方 zh-CN 多作“扩展程序” | official |
| [ ] | File Permissions | 文件权限 | 否 | 官方术语 | official |
| [ ] | Model | 模型 | 否 | 官方术语 | official |
| [ ] | Orchestrator | 编排器 | 否 | 官方部分词条保留 Orchestrator；独立入口统一“编排器” | official |
| [ ] | Passkey | 通行密钥 | 否 | 官方无对应词条；采用常见中文译名 | official |
| [ ] | Plugin | 插件 | 否 | 官方术语 | official |
| [ ] | Project | 项目 | 否 | 官方术语 | official |
| [ ] | Prompt | 提示词 | 否 | 官方术语 | official |
| [ ] | Review | 审查 / 查看 | 否 | 按语境：权限卡片“Require Review → 需要审查”；托盘“Review in Hub → 在 Hub 中查看” | official |
| [ ] | Sandbox | 沙箱 | 否 | 与官方“Proceed in Sandbox → 在沙箱中继续”一致 | official |
| [ ] | Settings | 设置 | 否 | 官方术语 | official |
| [ ] | Side Question | 支线提问 | 否 | 官方术语（官方另有“分支问题/侧边提问”变体，新译文统一“支线提问”） | official |
| [ ] | Sidecar | Sidecar | 是 | 保留英文 | official |
| [ ] | Skill | Skill | 是 | 保留英文（官方词条混用 Skill/技能，按需求附录 B 保留） | official |
| [ ] | Subagent | 子智能体 | 否 | 官方术语 | official |
| [ ] | Task | 任务 | 否 | 官方术语 | official |
| [ ] | Terminal | 终端 | 否 | 官方术语 | official |
| [ ] | Trajectory | 轨迹 | 否 | 官方术语 | official |
| [ ] | Workflow | 工作流 | 否 | 官方术语 | official |
| [ ] | Workspace | 工作区 | 否 | 官方术语 | official |

