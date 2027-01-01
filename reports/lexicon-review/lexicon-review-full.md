# 词库人工终审对照表（T-M2-01）

> 范围：kind=all，sample=0（0 表示全部），seed=20261226。审校流程见 `docs/glossary.md` 与 `docs/requirements.md` §10 第 4 条；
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

## 主进程词库（main.json）抽样 270 / 270 条

| 审校 | key | module | 英文 | 中文 | 说明 | 状态 |
| --- | --- | --- | --- | --- | --- | --- |
| [ ] | `computer.overlay.agentPrefix` | computer | Agent: {label} | 智能体：{label} | 屏幕浮层智能体名称前缀 | ai-reviewed |
| [ ] | `computer.overlay.unnamed` | computer | unnamed | 未命名 | 空标签兜底 | ai-reviewed |
| [ ] | `deviceChooser.cancel` | deviceChooser | Cancel | 取消 | 保持 cancelId 语义 | ai-reviewed |
| [ ] | `deviceChooser.kind.hid` | deviceChooser | HID device | HID 设备 |  | ai-reviewed |
| [ ] | `deviceChooser.kind.serial` | deviceChooser | serial port | 串行端口 |  | ai-reviewed |
| [ ] | `deviceChooser.kind.usb` | deviceChooser | USB device | USB 设备 |  | ai-reviewed |
| [ ] | `deviceChooser.message` | deviceChooser | {origin} wants to connect to a {noun} | {origin} 想要连接到 {noun} | {noun} 取 kind.* 译文 | ai-reviewed |
| [ ] | `deviceChooser.none` | deviceChooser | No compatible devices found. | 未找到兼容的设备。 |  | ai-reviewed |
| [ ] | `deviceChooser.select` | deviceChooser | Select a device: | 选择设备： |  | ai-reviewed |
| [ ] | `deviceChooser.title` | deviceChooser | Connect a device | 连接设备 |  | ai-reviewed |
| [ ] | `deviceChooser.unknownDevice` | deviceChooser | Unknown device | 未知设备 | 设备名缺失时的兜底 | ai-reviewed |
| [ ] | `disconnected.body.connectingAgentsRunning` | disconnected | Agents keep running on {host}. | 智能体仍在 {host} 上运行。 |  | ai-reviewed |
| [ ] | `disconnected.body.connectingServerStopped` | disconnected | Its server on {host} stopped, and its agents with it. | {host} 上的服务器已停止，其上的智能体也随之停止。 |  | ai-reviewed |
| [ ] | `disconnected.body.disconnectedAgentsRunning` | disconnected | Agents keep running on {host} unless its server stopped. | 除非其服务器已停止，否则智能体仍在 {host} 上运行。 |  | ai-reviewed |
| [ ] | `disconnected.body.disconnectedServerStopped` | disconnected | Its agents on {host} stopped with it. | 它在 {host} 上的智能体也已随服务器停止。 |  | ai-reviewed |
| [ ] | `disconnected.body.serverRestarting` | disconnected | This window opens it again once it has started. | 服务器启动后，此窗口会再次打开它。 |  | ai-reviewed |
| [ ] | `disconnected.button.close` | disconnected | Close | 关闭 |  | ai-reviewed |
| [ ] | `disconnected.button.reconnect` | disconnected | Reconnect | 重新连接 | data: 页面按钮，保持 href/token 逻辑 | ai-reviewed |
| [ ] | `disconnected.button.stop` | disconnected | Stop Server | 停止服务器 |  | ai-reviewed |
| [ ] | `disconnected.heading.disconnected` | disconnected | Disconnected from {host} | 已断开与 {host} 的连接 |  | ai-reviewed |
| [ ] | `disconnected.heading.reconnecting` | disconnected | Reconnecting to {host}… | 正在重新连接到 {host}… |  | ai-reviewed |
| [ ] | `disconnected.heading.restarting` | disconnected | Restarting the Antigravity server on {host}… | 正在重启 {host} 上的 Antigravity 服务器… |  | ai-reviewed |
| [ ] | `disconnected.title.disconnected` | disconnected | Disconnected | 已断开连接 |  | ai-reviewed |
| [ ] | `disconnected.title.reconnecting` | disconnected | Reconnecting… | 正在重新连接… |  | ai-reviewed |
| [ ] | `disconnected.title.restarting` | disconnected | Restarting… | 正在重启… | HTML <title> 与页面标题 | ai-reviewed |
| [ ] | `ipc.dialog.openWorkspace.title` | ipc | Open workspace | 打开工作区 |  | ai-reviewed |
| [ ] | `ipc.dialog.openWorkspaces.title` | ipc | Open workspaces | 打开工作区 | 多选目录对话框 | ai-reviewed |
| [ ] | `ipc.dialog.selectDownloadFolder.title` | ipc | Select Download Folder | 选择下载文件夹 |  | ai-reviewed |
| [ ] | `ipc.folder.cannotOpen.title` | ipc | Cannot open folder | 无法打开文件夹 | showErrorBox 标题，详情原样 | ai-reviewed |
| [ ] | `ipc.folder.windowsFilesystem.title` | ipc | Folder is on the Windows filesystem | 文件夹位于 Windows 文件系统 |  | ai-reviewed |
| [ ] | `main.dialog.quit.cancel` | main | Cancel | 取消 | 保持 cancelId 语义 | ai-reviewed |
| [ ] | `main.dialog.quit.detail` | main | There may be agents or background tasks running. | 可能有智能体或后台任务正在运行。 |  | ai-reviewed |
| [ ] | `main.dialog.quit.message` | main | Are you sure you want to quit? | 确定要退出吗？ |  | ai-reviewed |
| [ ] | `main.dialog.quit.quit` | main | Quit | 退出 | 保持 defaultId 语义 | ai-reviewed |
| [ ] | `main.dialog.quit.title` | main | Confirm Quit | 确认退出 |  | ai-reviewed |
| [ ] | `main.error.binaryNotFound.detail` | main | language_server binary not found at: {binaryPath}  Please build set a valid location. | 未找到 language_server 二进制文件，路径： {binaryPath}  请构建应用或设置有效的位置。 | 原文 "Please build set a valid location" 按语义翻译 | ai-reviewed |
| [ ] | `main.error.binaryNotFound.title` | main | Binary not found | 未找到二进制文件 | dialog.showErrorBox 标题 | ai-reviewed |
| [ ] | `main.error.startupFailed.title` | main | Startup failed | 启动失败 | dialog.showErrorBox 标题；详情为 err.message 原样 | ai-reviewed |
| [ ] | `main.wsl.installFailed` | main | Failed to install the server into WSL distro "{distro}": {error} | 无法将服务器安装到 WSL 发行版“{distro}”： {error} | detail 含缩进与原始错误，不改写 error | ai-reviewed |
| [ ] | `main.wsl.notFound.detail` | main | Antigravity opened on Windows instead. | Antigravity 改为在 Windows 上打开。 |  | ai-reviewed |
| [ ] | `main.wsl.notFound.message` | main | The WSL distro "{distro}" is no longer installed. | WSL 发行版“{distro}”已不再安装。 |  | ai-reviewed |
| [ ] | `main.wsl.notFound.title` | main | WSL distro not found | 未找到 WSL 发行版 |  | ai-reviewed |
| [ ] | `main.wsl.setupFailed.title` | main | WSL setup failed | WSL 设置失败 |  | ai-reviewed |
| [ ] | `menu.app.about` | menu | About Antigravity | 关于 Antigravity | 应用名保留 | ai-reviewed |
| [ ] | `menu.app.hide` | menu | Hide Antigravity | 隐藏 Antigravity |  | ai-reviewed |
| [ ] | `menu.app.hideOthers` | menu | Hide Others | 隐藏其他 |  | ai-reviewed |
| [ ] | `menu.app.quit` | menu | Quit Antigravity | 退出 Antigravity |  | ai-reviewed |
| [ ] | `menu.app.services` | menu | Services | 服务 |  | ai-reviewed |
| [ ] | `menu.app.showAll` | menu | Show All | 全部显示 |  | ai-reviewed |
| [ ] | `menu.edit` | menu | Edit | 编辑 | 顶层菜单 | ai-reviewed |
| [ ] | `menu.edit.copy` | menu | Copy | 复制 |  | ai-reviewed |
| [ ] | `menu.edit.cut` | menu | Cut | 剪切 |  | ai-reviewed |
| [ ] | `menu.edit.delete` | menu | Delete | 删除 |  | ai-reviewed |
| [ ] | `menu.edit.paste` | menu | Paste | 粘贴 |  | ai-reviewed |
| [ ] | `menu.edit.pasteAndMatchStyle` | menu | Paste and Match Style | 粘贴并匹配样式 | 跨平台模板项 | ai-reviewed |
| [ ] | `menu.edit.redo` | menu | Redo | 重做 |  | ai-reviewed |
| [ ] | `menu.edit.selectAll` | menu | Select All | 全选 |  | ai-reviewed |
| [ ] | `menu.edit.undo` | menu | Undo | 撤销 | 页面命令 role 项 | ai-reviewed |
| [ ] | `menu.file` | menu | File | 文件 | 顶层菜单 | ai-reviewed |
| [ ] | `menu.file.checkForUpdates` | menu | Check for Updates | 检查更新 | macOS 应用菜单项 | ai-reviewed |
| [ ] | `menu.file.connectWsl` | menu | Connect to WSL | 连接到 WSL | 异步追加到 File 菜单 | ai-reviewed |
| [ ] | `menu.file.docs` | menu | Docs | 文档 | Help 菜单首项（Windows 隐藏标题栏时经托盘/其他路径） | ai-reviewed |
| [ ] | `menu.file.exit` | menu | Exit | 退出 | Windows File 菜单末项 | ai-reviewed |
| [ ] | `menu.file.newWindow` | menu | New Window | 新建窗口 |  | ai-reviewed |
| [ ] | `menu.file.reopenLocally` | menu | Reopen Locally | 在本地重新打开 | WSL 模式下追加到 File 菜单 | ai-reviewed |
| [ ] | `menu.help` | menu | Help | 帮助 | 顶层菜单 | ai-reviewed |
| [ ] | `menu.view` | menu | View | 视图 | 顶层菜单 | ai-reviewed |
| [ ] | `menu.view.actualSize` | menu | Actual Size | 实际大小 | Zoom 重置项 | ai-reviewed |
| [ ] | `menu.view.forceReload` | menu | Force Reload | 强制重新加载 |  | ai-reviewed |
| [ ] | `menu.view.reload` | menu | Reload | 重新加载 |  | ai-reviewed |
| [ ] | `menu.view.toggleDevTools` | menu | Toggle Developer Tools | 切换开发者工具 |  | ai-reviewed |
| [ ] | `menu.view.toggleFullScreen` | menu | Toggle Full Screen | 切换全屏 | role=togglefullscreen | ai-reviewed |
| [ ] | `menu.view.zoomIn` | menu | Zoom In | 放大 | 含隐藏的 Ctrl+= 别名项 | ai-reviewed |
| [ ] | `menu.view.zoomOut` | menu | Zoom Out | 缩小 |  | ai-reviewed |
| [ ] | `menu.window` | menu | Window | 窗口 | 顶层菜单 | ai-reviewed |
| [ ] | `menu.window.bringAllToFront` | menu | Bring All to Front | 前置全部窗口 | macOS 模板项 | ai-reviewed |
| [ ] | `menu.window.close` | menu | Close | 关闭 |  | ai-reviewed |
| [ ] | `menu.window.closeWindow` | menu | Close Window | 关闭窗口 | 多窗口平台模板项 | ai-reviewed |
| [ ] | `menu.window.minimize` | menu | Minimize | 最小化 |  | ai-reviewed |
| [ ] | `menu.window.zoom` | menu | Zoom | 缩放 | Window 菜单窗口缩放项 | ai-reviewed |
| [ ] | `popup.connectionInfo.label` | popup-security | Connection info… | 连接信息… | 右键菜单项 | ai-reviewed |
| [ ] | `popup.connectionInfo.title` | popup-security | Connection info | 连接信息 |  | ai-reviewed |
| [ ] | `popup.edit.copy` | popup-security | Copy | 复制 | 共享菜单 role 译文（同 menu.edit.copy） | ai-reviewed |
| [ ] | `popup.edit.cut` | popup-security | Cut | 剪切 | 共享菜单 role 译文（同 menu.edit.cut） | ai-reviewed |
| [ ] | `popup.edit.paste` | popup-security | Paste | 粘贴 | 共享菜单 role 译文（同 menu.edit.paste） | ai-reviewed |
| [ ] | `popup.edit.selectAll` | popup-security | Select All | 全选 | 共享菜单 role 译文（同 menu.edit.selectAll） | ai-reviewed |
| [ ] | `popup.security.certificate.details` | popup-security | Certificate details | 证书详情 |  | ai-reviewed |
| [ ] | `popup.security.certificate.error` | popup-security | Error: {error} | 错误：{error} |  | ai-reviewed |
| [ ] | `popup.security.certificate.issuedBy` | popup-security | Issued by: {issuer} | 颁发者：{issuer} |  | ai-reviewed |
| [ ] | `popup.security.certificate.issuedTo` | popup-security | Issued to: {name} | 颁发给：{name} |  | ai-reviewed |
| [ ] | `popup.security.certificate.protocol` | popup-security | Protocol: {protocol} | 协议：{protocol} |  | ai-reviewed |
| [ ] | `popup.security.certificate.valid` | popup-security | Certificate is valid | 证书有效 |  | ai-reviewed |
| [ ] | `popup.security.certificate.validFrom` | popup-security | Valid from: {date} | 生效时间：{date} |  | ai-reviewed |
| [ ] | `popup.security.certificate.validUntil` | popup-security | Valid until: {date} | 到期时间：{date} |  | ai-reviewed |
| [ ] | `popup.security.neutralSummary` | popup-security | Connection security information is not available for this page | 此页面无法提供连接安全信息 |  | ai-reviewed |
| [ ] | `popup.security.notSecure` | popup-security | Not secure | 不安全 | 弹窗标题栏安全标签 | ai-reviewed |
| [ ] | `popup.security.notSecureBody` | popup-security | You should not enter any sensitive information on this site (for example, passwords or credit cards), because it could be stolen by attackers. | 请勿在此网站上输入任何敏感信息（例如密码或信用卡），因为它们可能会被攻击者窃取。 |  | ai-reviewed |
| [ ] | `popup.security.notSecureTitle` | popup-security | Your connection to this site is not secure | 您与此网站的连接不安全 |  | ai-reviewed |
| [ ] | `popup.security.notSecureWarn` | popup-security | ⚠ Not secure | ⚠ 不安全 |  | ai-reviewed |
| [ ] | `popup.security.secureBody` | popup-security | Your information (for example, passwords or credit card numbers) is private when it is sent to this site. | 发送到此网站的信息（例如密码或信用卡号）将受到保护。 |  | ai-reviewed |
| [ ] | `popup.security.secureTitle` | popup-security | Connection is secure | 连接安全 |  | ai-reviewed |
| [ ] | `popup.security.thisPage` | popup-security | This page | 此页面 |  | ai-reviewed |
| [ ] | `popup.security.unknownDate` | popup-security | unknown | 未知 | 证书日期缺失时的兜底 | ai-reviewed |
| [ ] | `provisionSplash.settingUpWsl` | splash | Setting up WSL: {distro} | 正在设置 WSL：{distro} |  | ai-reviewed |
| [ ] | `remote.cancel` | remote | Cancel | 取消 |  | ai-reviewed |
| [ ] | `remote.chooseAnotherConfigFile.confirm` | remote | Choose Another File… | 选择其他文件… | 按钮顺序不可变 | ai-reviewed |
| [ ] | `remote.chooseAnotherConfigFile.title` | remote | Choose another SSH config file | 选择其他 SSH 配置文件 |  | ai-reviewed |
| [ ] | `remote.chooseConfigFile.title` | remote | Choose an SSH config file | 选择 SSH 配置文件 |  | ai-reviewed |
| [ ] | `remote.configProblem.cannotBeConfig` | remote | {fileName} can't be the SSH config file | {fileName} 不能作为 SSH 配置文件 |  | ai-reviewed |
| [ ] | `remote.configProblem.invalidPrefix` | remote | The SSH config file {problem} | SSH 配置文件{problem} |  | ai-reviewed |
| [ ] | `remote.configProblem.message` | remote | {fileName} {what} | {fileName}{what} | 源为 `${name} ${problem.what}`；中文去掉中间空格 | ai-reviewed |
| [ ] | `remote.configProblem.notAFile` | remote | {fileName} isn't a file. | {fileName} 不是文件。 |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigBinary` | remote | it's a binary file | 它是二进制文件 |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigChoose` | remote | Choose a file of ssh settings, such as ~/.ssh/config. | 请选择 SSH 配置文件（例如 ~/.ssh/config）。 | CHOOSE_CONFIG | ai-reviewed |
| [ ] | `remote.configProblem.notConfigHostKeys` | remote | it lists SSH host keys, like known_hosts | 其中列出了 SSH 主机密钥（如 known_hosts） |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigKey` | remote | it holds a key or certificate | 其中包含密钥或证书 |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigPublicKeys` | remote | it holds SSH public keys, like a .pub or authorized_keys file | 其中包含 SSH 公钥（如 .pub 或 authorized_keys 文件） |  | ai-reviewed |
| [ ] | `remote.configProblem.notConfigWhat` | remote | isn't an SSH config file | 不是 SSH 配置文件 | NOT_CONFIG | ai-reviewed |
| [ ] | `remote.configProblem.notOwnedOrWritable` | remote | {fileName} can be changed by others: it must be yours or root's, and not group- or world-writable. | {fileName} 可能被其他人更改：它必须归您或 root 所有，且不能对用户组或其他用户可写。 |  | ai-reviewed |
| [ ] | `remote.configProblem.unreadableBomWhy` | remote | it starts with a byte-order mark | 它以字节顺序标记开头 |  | ai-reviewed |
| [ ] | `remote.configProblem.unreadableSaveAsUtf8` | remote | Save it as UTF-8 without a byte-order mark. | 请将其保存为不带字节顺序标记的 UTF-8。 | SAVE_AS_UTF8 | ai-reviewed |
| [ ] | `remote.configProblem.unreadableUtf16Why` | remote | it's saved as UTF-16 | 它以 UTF-16 编码保存 |  | ai-reviewed |
| [ ] | `remote.configProblem.unreadableWhat` | remote | is saved in a way ssh can't read | 的保存方式导致 ssh 无法读取 | UNREADABLE | ai-reviewed |
| [ ] | `remote.error.authFailed.no` | remote-error | SSH authentication failed. Antigravity can't answer password or code prompts on Windows yet: set up key-based login with ssh-agent, then try again. | SSH 身份验证失败。Antigravity 目前无法在 Windows 上应答密码或验证码提示：请先使用 ssh-agent 配置基于密钥的登录，然后重试。 | 无法弹出提示时 | ai-reviewed |
| [ ] | `remote.error.authFailed.onReconnect` | remote-error | SSH authentication failed. Click Reconnect to sign in again. | SSH 身份验证失败。请点击“重新连接”再次登录。 | 自动重连场景 | ai-reviewed |
| [ ] | `remote.error.authFailed.yes` | remote-error | SSH authentication failed. Check your password, code or keys, then try again. | SSH 身份验证失败。请检查您的密码、验证码或密钥，然后重试。 | 可交互提示时 | ai-reviewed |
| [ ] | `remote.error.cancelled` | remote | Connection cancelled. | 连接已取消。 |  | ai-reviewed |
| [ ] | `remote.error.codeAndLogs` | remote-error | Error code: {code} Logs: {logPath} | 错误代码：{code} 日志：{logPath} |  | ai-reviewed |
| [ ] | `remote.error.connectionClosed` | remote-error | The SSH connection closed. Check your network connection, then reconnect. | SSH 连接已关闭。请检查网络连接，然后重新连接。 |  | ai-reviewed |
| [ ] | `remote.error.connectionClosedBeforeFinished` | remote | The connection was closed before it finished. | 连接在完成前已关闭。 |  | ai-reviewed |
| [ ] | `remote.error.connectionFailedDetail` | remote-error | Couldn't connect to the SSH host. Check its name, your network and ssh config (e.g. a ProxyCommand), and that ssh to it works in a terminal. | 无法连接到 SSH 主机。请检查主机名、网络和 SSH 配置（例如 ProxyCommand），并确认在终端中执行 ssh 能正常连接。 | 源在 prompts==="no" 时追加 " without a prompt"，M3 组合时补充“且无法应答提示” | ai-reviewed |
| [ ] | `remote.error.connectionFailedTitle` | remote | SSH connection failed | SSH 连接失败 | 对话框标题 | ai-reviewed |
| [ ] | `remote.error.couldNotLoadWindow` | remote | Could not load {label} ({detail}). | 无法加载 {label}（{detail}）。 |  | ai-reviewed |
| [ ] | `remote.error.forwardingProhibited` | remote-error | SSH port forwarding failed. Make sure the server allows TCP forwarding (AllowTcpForwarding) for your account, then try again. | SSH 端口转发失败。请确保服务器允许您的账号使用 TCP 转发（AllowTcpForwarding），然后重试。 |  | ai-reviewed |
| [ ] | `remote.error.hostKeyRejected.no` | remote-error | The host's SSH key is unknown or has changed. Save it with ssh in a terminal. If it changed, ask the host's owner first: the connection may be intercepted. | 该主机的 SSH 密钥未知或已更改。请在终端中使用 ssh 保存该密钥。如果密钥已更改，请先询问主机所有者：连接可能已被拦截。 |  | ai-reviewed |
| [ ] | `remote.error.hostKeyRejected.other` | remote-error | The host's SSH key has changed or isn't trusted. If it changed, ask the host's owner first: the connection may be intercepted. | 该主机的 SSH 密钥已更改或不受信任。如果密钥已更改，请先询问主机所有者：连接可能已被拦截。 |  | ai-reviewed |
| [ ] | `remote.error.installFailed` | remote-error | Couldn't install the Antigravity server on the SSH host. Make sure it has free disk space, and that it or this computer can download from the internet. | 无法在 SSH 主机上安装 Antigravity 服务器。请确保该主机有足够的空闲磁盘空间，并且该主机或本机可以访问互联网下载。 |  | ai-reviewed |
| [ ] | `remote.error.invalidDestination` | remote-error | That SSH host isn't valid. Enter an alias from your SSH config or a host like user@host or user@host:2222. | 该 SSH 主机无效。请输入 SSH 配置中的别名，或类似 user@host、user@host:2222 的主机。 |  | ai-reviewed |
| [ ] | `remote.error.loadWindowFailed` | remote | Could not load its window | 无法加载其窗口 |  | ai-reviewed |
| [ ] | `remote.error.logsLine` | remote-error | Logs: {logPath} | 日志：{logPath} |  | ai-reviewed |
| [ ] | `remote.error.lsStartFailed` | remote-error | The Antigravity server failed to start on the SSH host. See its log in ~/{installRoot}/data on that host. | Antigravity 服务器在 SSH 主机上启动失败。请查看该主机上 ~/{installRoot}/data 中的日志。 | {installRoot} 固定为 .antigravity-hub-server | ai-reviewed |
| [ ] | `remote.error.lsStopped` | remote-error | The Antigravity server on the SSH host stopped. Reconnect to start it again. | SSH 主机上的 Antigravity 服务器已停止。请重新连接以再次启动它。 |  | ai-reviewed |
| [ ] | `remote.error.reconnectFailed` | remote | Reconnect failed | 重新连接失败 |  | ai-reviewed |
| [ ] | `remote.error.reportedBy` | remote-error | {reportedBy} reported: {message} | {reportedBy} 报告：{message} |  | ai-reviewed |
| [ ] | `remote.error.restartFailed` | remote | Restart failed | 重启失败 |  | ai-reviewed |
| [ ] | `remote.error.serverTooOld` | remote-error | The remote server is out of date. Reconnect to restart and update it. | 远程服务器版本过旧。请重新连接以重启并更新它。 |  | ai-reviewed |
| [ ] | `remote.error.sharedHomeUnsupported` | remote-error | Another host that shares your home directory runs the Antigravity server. Connect to that host, or connect again and choose Take Over. | 另一台与您共享主目录的主机正在运行 Antigravity 服务器。请连接到该主机，或重新连接并选择“接管”。 |  | ai-reviewed |
| [ ] | `remote.error.signInFailed` | remote | Sign-in failed | 登录失败 |  | ai-reviewed |
| [ ] | `remote.error.sshConfigInvalid` | remote-error | SSH can't use your SSH config file. Fix the problem ssh reports, or choose another config file. | SSH 无法使用您的 SSH 配置文件。请修复 ssh 报告的问题，或选择其他配置文件。 |  | ai-reviewed |
| [ ] | `remote.error.stopFailed` | remote | Could not stop the SSH server | 无法停止 SSH 服务器 |  | ai-reviewed |
| [ ] | `remote.error.unknown` | remote-error | Couldn't connect to the SSH host. Try ssh to it in a terminal, and see the Antigravity log for details. | 无法连接到 SSH 主机。请在终端中尝试 ssh 连接，并查看 Antigravity 日志了解详情。 |  | ai-reviewed |
| [ ] | `remote.error.unknownCode` | remote-error | Couldn't connect to the SSH host ({code}). | 无法连接到 SSH 主机（{code}）。 |  | ai-reviewed |
| [ ] | `remote.error.unsupportedHost` | remote-error | The SSH host isn't supported. {requirement} Windows and macOS hosts aren't supported yet. | 不支持该 SSH 主机。{requirement} 尚不支持 Windows 和 macOS 主机。 | {requirement} 取 remote.linuxHostNeeded | ai-reviewed |
| [ ] | `remote.error.windowStopped` | remote | The window stopped unexpectedly ({reason}). | 窗口意外停止（{reason}）。 |  | ai-reviewed |
| [ ] | `remote.error.windowsHost` | remote-error | Windows SSH hosts aren't supported yet. {requirement} | 尚不支持 Windows SSH 主机。{requirement} |  | ai-reviewed |
| [ ] | `remote.invalidHost` | remote | Enter an SSH host, for example "devbox" or "user@host". | 请输入 SSH 主机，例如“devbox”或“user@host”。 |  | ai-reviewed |
| [ ] | `remote.linuxHostNeeded` | remote-error | Antigravity needs a Linux host on x64 or arm64 with glibc 2.26 or newer. | Antigravity 需要运行在 x64 或 arm64 架构、glibc 2.26 或更高版本的 Linux 主机。 |  | ai-reviewed |
| [ ] | `remote.mic.allow` | remote | Allow | 允许 |  | ai-reviewed |
| [ ] | `remote.mic.deny` | remote | Don't Allow | 不允许 |  | ai-reviewed |
| [ ] | `remote.mic.detail` | remote | The page in this window comes from {label}. If you allow it, that host can use this computer's microphone for voice whenever one of its windows is open. Antigravity asks again after you quit it. | 此窗口中的页面来自 {label}。如果您允许，该主机就可以在其任一窗口打开期间使用本计算机的麦克风进行语音功能。退出 Antigravity 后，下次会再次询问。 |  | ai-reviewed |
| [ ] | `remote.mic.message` | remote | Allow {label} to use your microphone? | 允许 {label} 使用您的麦克风吗？ |  | ai-reviewed |
| [ ] | `remote.mic.title` | remote | Microphone access | 麦克风访问权限 |  | ai-reviewed |
| [ ] | `remote.signIn.confirmButton` | remote | Sign In | 登录 |  | ai-reviewed |
| [ ] | `remote.signIn.detail` | remote | Continue only if you just chose to sign in with your organization in this window. {label} will get access to your organization's Google Cloud account.  | 仅当您刚刚选择在此窗口中使用组织账号登录时才继续。{label} 将获得对您的组织的 Google Cloud 账号的访问权限。  | 源由 3 个相邻字符串与换行拼接，词条按整句归一 | ai-reviewed |
| [ ] | `remote.signIn.finish.detail` | remote | Continue only if you just chose to sign in from the {label} window. Your browser opens the sign-in page; once you sign in, {label} gets access to that account. Sign-in page: {origin} | 仅当您刚刚选择从 {label} 窗口登录时才继续。浏览器会打开登录页面；登录完成后，{label} 将获得该账号的访问权限。 登录页面：{origin} | 源由 4 个相邻字符串拼接，词条按整句归一 | ai-reviewed |
| [ ] | `remote.signIn.finish.message` | remote | Finish this sign-in on {label}? | 要在 {label} 上完成此登录吗？ |  | ai-reviewed |
| [ ] | `remote.signIn.identityProvider` | remote | Identity provider: {provider} | 身份提供方：{provider} |  | ai-reviewed |
| [ ] | `remote.signIn.message` | remote | Sign in to your organization for {label}? | 要为 {label} 登录您的组织账号吗？ |  | ai-reviewed |
| [ ] | `remote.signIn.title` | remote | Sign in | 登录 |  | ai-reviewed |
| [ ] | `remote.signIn.workforcePool` | remote | Workforce pool: {pool}  Provider: {provider} | 员工池：{pool}  提供方：{provider} |  | ai-reviewed |
| [ ] | `remote.sshConfig.tooLong` | remote | The SSH config file must be a path of at most 4 KiB. | SSH 配置文件路径不得超过 4 KiB。 | BAD_CONFIG_FILE | ai-reviewed |
| [ ] | `remote.status.attached` | remote-error | Connecting to the running server on {label}… | 正在连接到 {label} 上正在运行的服务器… |  | ai-reviewed |
| [ ] | `remote.status.checking` | remote-error | Checking {label}… | 正在检查 {label}… | describeStatus | ai-reviewed |
| [ ] | `remote.status.checkingOtherHost` | remote-error | Checking whether another host still runs your Antigravity server… | 正在检查是否仍有其他主机在运行您的 Antigravity 服务器… |  | ai-reviewed |
| [ ] | `remote.status.downloading` | remote-error | Downloading the Antigravity server on {label}… | 正在下载 {label} 上的 Antigravity 服务器… |  | ai-reviewed |
| [ ] | `remote.status.installed` | remote-error | Installed the Antigravity server on {label}. | 已在 {label} 上安装 Antigravity 服务器。 |  | ai-reviewed |
| [ ] | `remote.status.invalidBinaryRemoved` | remote-error | Replacing an invalid server binary on {label}… | 正在替换 {label} 上的无效服务器二进制文件… |  | ai-reviewed |
| [ ] | `remote.status.replacing` | remote-error | Restarting the Antigravity server on {label}… | 正在重启 {label} 上的 Antigravity 服务器… |  | ai-reviewed |
| [ ] | `remote.status.starting` | remote-error | Starting the Antigravity server on {label}… | 正在启动 {label} 上的 Antigravity 服务器… |  | ai-reviewed |
| [ ] | `remote.status.takingOver` | remote-error | Moving the Antigravity server to {label}… | 正在将 Antigravity 服务器迁移到 {label}… |  | ai-reviewed |
| [ ] | `remote.status.waiting` | remote-error | Waiting for another window to finish installing on {label}… | 正在等待另一个窗口完成在 {label} 上的安装… |  | ai-reviewed |
| [ ] | `remote.status.waitingForAnswer` | remote-error | Waiting for your answer… | 正在等待您的回答… |  | ai-reviewed |
| [ ] | `remote.stopServer.confirmButton` | remote | Stop Server | 停止服务器 |  | ai-reviewed |
| [ ] | `remote.stopServer.detail1` | remote | Agents running on this host will stop and its window will close.  | 此主机上运行的智能体都将停止，其窗口也会关闭。 | 源为相邻拼接片段之一 | ai-reviewed |
| [ ] | `remote.stopServer.detail2` | remote | The server starts again the next time you connect. | 下次连接时，服务器会重新启动。 |  | ai-reviewed |
| [ ] | `remote.stopServer.message` | remote | Stop the Antigravity server on {label}? | 要停止 {label} 上的 Antigravity 服务器吗？ |  | ai-reviewed |
| [ ] | `remote.stopServer.notConnected.detail` | remote | Reconnect first, then stop its server. | 请先重新连接，然后再停止其服务器。 |  | ai-reviewed |
| [ ] | `remote.stopServer.notConnected.message` | remote | Not connected to {label} | 未连接到 {label} |  | ai-reviewed |
| [ ] | `remote.stopServer.title` | remote | Stop SSH server | 停止 SSH 服务器 |  | ai-reviewed |
| [ ] | `remote.takeover.button` | remote | Take Over | 接管 |  | ai-reviewed |
| [ ] | `remote.takeover.detail1` | remote | {label} reached {here} this time. Cancel and reconnect to try again for {host}, or take over to stop the server on {host}, and its agents, and run it on {here} instead. | {label} 这次连接到了 {here}。请取消并重新连接以重试连接 {host}，或选择接管以停止 {host} 上的服务器及其智能体，并改为在 {here} 上运行。 |  | ai-reviewed |
| [ ] | `remote.takeover.detail2` | remote | {label} reached {here}. Take over to stop the server on {host}, and its agents, and run it on {here} instead. To keep it running, connect to {host}. | {label} 连接到了 {here}。选择接管可停止 {host} 上的服务器及其智能体，并改为在 {here} 上运行。若要保持其运行，请连接到 {host}。 |  | ai-reviewed |
| [ ] | `remote.takeover.detail3` | remote | {label} reached {here}. Take over only if that server no longer runs, for example if {host} was shut down or replaced: if it still runs, both servers would write the same files. To check, connect to {host}. | {label} 连接到了 {here}。仅当该服务器已不再运行（例如 {host} 已关机或被替换）时才选择接管：如果它仍在运行，两台服务器会写入相同的文件。请连接到 {host} 进行检查。 |  | ai-reviewed |
| [ ] | `remote.takeover.message1` | remote | This window's Antigravity server runs on {host}, another machine that shares your home directory. | 此窗口的 Antigravity 服务器运行在 {host} 上，这是另一台共享您的主目录的机器。 |  | ai-reviewed |
| [ ] | `remote.takeover.message2` | remote | Your Antigravity server runs on {host}, another machine that shares your home directory. | 您的 Antigravity 服务器运行在 {host} 上，这是另一台共享您的主目录的机器。 |  | ai-reviewed |
| [ ] | `remote.takeover.message3` | remote | {host}, another machine that shares your home directory, started your Antigravity server. | 与您共享主目录的另一台机器 {host} 启动了您的 Antigravity 服务器。 |  | ai-reviewed |
| [ ] | `remote.takeover.title` | remote | Shared home directory | 共享主目录 |  | ai-reviewed |
| [ ] | `remote.window.title` | ssh-prompts | SSH: {label} | SSH：{label} | SSH 提示窗口与对话框标题 | ai-reviewed |
| [ ] | `ssh.page.cancel` | ssh-prompts | Cancel | 取消 |  | ai-reviewed |
| [ ] | `ssh.page.connectingTo` | ssh-prompts | Connecting to | 正在连接到 | HTML 段落前缀，后接主机名 <span> | ai-reviewed |
| [ ] | `ssh.page.continue` | ssh-prompts | Continue | 继续 |  | ai-reviewed |
| [ ] | `ssh.page.retry` | ssh-prompts | Asked again: your last answer may not have worked. | 再次询问：您上次的回答可能无效。 | 重试提示 | ai-reviewed |
| [ ] | `ssh.page.tooLong` | ssh-prompts | That's too long. | 内容过长。 |  | ai-reviewed |
| [ ] | `ssh.prompt.confirmNewPassword` | ssh-prompts | Confirm new password | 确认新密码 |  | ai-reviewed |
| [ ] | `ssh.prompt.currentPassword` | ssh-prompts | Current password | 当前密码 |  | ai-reviewed |
| [ ] | `ssh.prompt.dialog.cancel` | ssh-prompts | Cancel | 取消 | 仅 notice 类提示的按钮 | ai-reviewed |
| [ ] | `ssh.prompt.dialog.no` | ssh-prompts | No | 否 |  | ai-reviewed |
| [ ] | `ssh.prompt.dialog.yes` | ssh-prompts | Yes | 是 | 确认按钮顺序不可变 | ai-reviewed |
| [ ] | `ssh.prompt.newPassword` | ssh-prompts | New password | 新密码 |  | ai-reviewed |
| [ ] | `ssh.prompt.passphrase` | ssh-prompts | Passphrase | 密钥口令 |  | ai-reviewed |
| [ ] | `ssh.prompt.password` | ssh-prompts | Password | 密码 |  | ai-reviewed |
| [ ] | `ssh.prompt.pin` | ssh-prompts | PIN | PIN | 官方词条中 PIN 保留英文 | ai-reviewed |
| [ ] | `ssh.prompt.title.acceptUpdatedHostKeys` | ssh-prompts | Accept updated host keys? | 接受更新后的主机密钥？ |  | ai-reviewed |
| [ ] | `ssh.prompt.title.addKeyToAgent` | ssh-prompts | Add {key} to ssh-agent? | 将 {key} 添加到 ssh-agent？ |  | ai-reviewed |
| [ ] | `ssh.prompt.title.connectAnyway` | ssh-prompts | Connect to {host} anyway? | 仍要连接到 {host} 吗？ | 主机密钥变更确认 | ai-reviewed |
| [ ] | `ssh.prompt.title.passwordFor` | ssh-prompts | Password for {who} | {who} 的密码 |  | ai-reviewed |
| [ ] | `ssh.prompt.title.pinFor` | ssh-prompts | PIN for {who} | {who} 的 PIN |  | ai-reviewed |
| [ ] | `ssh.prompt.title.questionFrom` | ssh-prompts | Question from {who} | 来自 {who} 的提问 |  | ai-reviewed |
| [ ] | `ssh.prompt.title.signInTo` | ssh-prompts | Sign in to {who} | 登录到 {who} |  | ai-reviewed |
| [ ] | `ssh.prompt.title.trust` | ssh-prompts | Trust {host}? | 信任 {host}？ | 主机密钥确认 | ai-reviewed |
| [ ] | `ssh.prompt.title.verificationCode` | ssh-prompts | Verification code for {who} | {who} 的验证码 |  | ai-reviewed |
| [ ] | `ssh.prompt.touchKey` | ssh-prompts | Touch your security key | 触碰您的安全密钥 | 安全密钥提示标题 | ai-reviewed |
| [ ] | `tray.agents.none` | tray | No agents running | 没有正在运行的智能体 | formatRunningAgentsLabel(0) 与初始菜单项共用 | ai-reviewed |
| [ ] | `tray.agents.one` | tray | {count} agent running | {count} 个智能体运行中 | 源按 count===1 分支；中文单复数同形 | ai-reviewed |
| [ ] | `tray.agents.other` | tray | {count} agents running | {count} 个智能体运行中 | 中文单复数同形 | ai-reviewed |
| [ ] | `tray.computer.agent` | tray | Agent | 智能体 | 未知智能体标签时的默认行标题 | ai-reviewed |
| [ ] | `tray.computer.denyAndStop` | tray | Deny && Stop | 拒绝并停止 | 源中 && 为 Electron 菜单助记符转义 | ai-reviewed |
| [ ] | `tray.computer.notification.needsConfirmation` | tray | An agent needs your confirmation | 智能体需要您的确认 |  | ai-reviewed |
| [ ] | `tray.computer.notification.needsPermission` | tray | An agent needs your permission | 智能体需要您的授权 |  | ai-reviewed |
| [ ] | `tray.computer.reviewInHub` | tray | Review in Hub | 在 Hub 中查看 | 仅唤起 Hub，不批准任何操作 | ai-reviewed |
| [ ] | `tray.computer.status.inControl` | tray | You're in control | 由您控制 | STATUS_TEXT | ai-reviewed |
| [ ] | `tray.computer.status.needsConfirmation` | tray | Needs confirmation | 需要确认 | STATUS_TEXT | ai-reviewed |
| [ ] | `tray.computer.status.needsPermission` | tray | Needs permission | 需要权限 | STATUS_TEXT | ai-reviewed |
| [ ] | `tray.computer.status.working` | tray | Working | 正在工作 | STATUS_TEXT | ai-reviewed |
| [ ] | `tray.computer.stop` | tray | Stop | 停止 |  | ai-reviewed |
| [ ] | `tray.computer.stopAll` | tray | Stop all desktop agents | 停止所有桌面端智能体 |  | ai-reviewed |
| [ ] | `tray.menu.openApp` | tray | Open {appName} | 打开 {appName} |  | ai-reviewed |
| [ ] | `tray.menu.quit` | tray | Quit | 退出 |  | ai-reviewed |
| [ ] | `tray.tooltip.format` | tray | {base} ({title}) | {base}（{title}） | 中文使用全角括号；title 为智能体数量状态 | ai-reviewed |
| [ ] | `updater.dialog.noUpdates` | updater | No updates available | 没有可用的更新 |  | ai-reviewed |
| [ ] | `updater.dialog.ok` | updater | OK | 确定 | 原生对话框按钮 | ai-reviewed |
| [ ] | `updater.dialog.title` | updater | Check for Updates | 检查更新 | 手动检查无更新时的对话框标题 | ai-reviewed |
| [ ] | `updater.step.checkForUpdates` | updater | Check for Updates | 检查更新 | MenuUpdateStep.CheckForUpdates | ai-reviewed |
| [ ] | `updater.step.checking` | updater | Checking for Updates... | 正在检查更新… | 省略号统一为 … | ai-reviewed |
| [ ] | `updater.step.downloading` | updater | Downloading Update... | 正在下载更新… |  | ai-reviewed |
| [ ] | `updater.step.restartToUpdate` | updater | Restart to Update | 重启以更新 |  | ai-reviewed |
| [ ] | `webauthn.choosePasskey.detail` | webauthn | Select a passkey account to continue: | 选择通行密钥账号以继续： |  | ai-reviewed |
| [ ] | `webauthn.choosePasskey.message` | webauthn | Sign in to {rp} | 登录到 {rp} |  | ai-reviewed |
| [ ] | `webauthn.choosePasskey.thisSite` | webauthn | this site | 此网站 | 依赖方 ID 缺失时的兜底 | ai-reviewed |
| [ ] | `webauthn.choosePasskey.title` | webauthn | Choose a Passkey | 选择通行密钥 |  | ai-reviewed |
| [ ] | `webview.clipboard.allow` | webview | Allow | 允许 |  | ai-reviewed |
| [ ] | `webview.clipboard.block` | webview | Block | 阻止 |  | ai-reviewed |
| [ ] | `webview.clipboard.detail` | webview | Only allow clipboard access if you expect this site to paste text or data. | 仅当您预计此网站需要粘贴文本或数据时，才允许访问剪贴板。 |  | ai-reviewed |
| [ ] | `webview.clipboard.message` | webview | {origin} wants to read your clipboard. | {origin} 想要读取您的剪贴板。 |  | ai-reviewed |
| [ ] | `webview.clipboard.title` | webview | Clipboard access | 剪贴板访问权限 |  | ai-reviewed |
| [ ] | `windowControls.close` | windowControls | Close | 关闭 | aria-label/title | ai-reviewed |
| [ ] | `windowControls.maximize` | windowControls | Maximize | 最大化 | aria-label/title | ai-reviewed |
| [ ] | `windowControls.minimize` | windowControls | Minimize | 最小化 | aria-label/title | ai-reviewed |
| [ ] | `wizard.downloadIde` | wizard | Download the Antigravity IDE | 下载 Antigravity IDE | 复选框标签 | ai-reviewed |
| [ ] | `wizard.explore` | wizard | Explore the new Antigravity | 探索新版 Antigravity | 主按钮 | ai-reviewed |
| [ ] | `wizard.imageAlt` | wizard | Antigravity Icon | Antigravity 图标 | alt 属性 | ai-reviewed |
| [ ] | `wizard.settingUp` | wizard | Setting up… | 正在设置… |  | ai-reviewed |
| [ ] | `wizard.welcome.body` | wizard | Antigravity has been redesigned to put agents first with new capabilities. If you'd still like a code editor, you can download it as a separate app named <b>Antigravity IDE</b>. | Antigravity 经过重新设计，以智能体为核心并带来全新功能。如果您仍需要代码编辑器，可以下载名为 <b>Antigravity IDE</b> 的独立应用。 | 保留 <b> 标签 | ai-reviewed |
| [ ] | `wizard.welcome.title` | wizard | Welcome to the new Antigravity! | 欢迎使用新版 Antigravity！ |  | ai-reviewed |
| [ ] | `wizard.window.title` | wizard | Welcome to Antigravity | 欢迎使用 Antigravity | <title> | ai-reviewed |
| [ ] | `wsl.error.cannotOpenInWsl` | wsl | This location cannot be opened in WSL: {winPath} | 无法在 WSL 中打开此位置：{winPath} |  | ai-reviewed |
| [ ] | `wsl.error.folderBelongsToOther` | wsl | This folder belongs to the WSL distro "{folderDistro}", but this window is connected to "{activeDistro}". | 此文件夹属于 WSL 发行版“{folderDistro}”，但当前窗口连接的是“{activeDistro}”。 |  | ai-reviewed |
| [ ] | `wsl.status.downloading` | wsl | Downloading the Antigravity binary… | 正在下载 Antigravity 二进制文件… |  | ai-reviewed |
| [ ] | `wsl.status.installing` | wsl | Installing into {distro}… | 正在安装到 {distro}… |  | ai-reviewed |
| [ ] | `wsl.warning.windowsFilesystem` | wsl | This folder is on the Windows filesystem. Accessing it from WSL (via /mnt) can be slow — for best performance keep projects inside the WSL filesystem. | 此文件夹位于 Windows 文件系统。从 WSL 访问它（通过 /mnt）可能较慢——为了获得最佳性能，请将项目保留在 WSL 文件系统内。 |  | ai-reviewed |

## 渲染层词库（renderer-extra.json）抽样 197 / 197 条

| 审校 | key / 英文 | 中文 | 位置 | 状态 |
| --- | --- | --- | --- | --- |
| [ ] | A few things to know and two settings to review. | 注意事项及两项需要检查的设置。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | A few things to know. | 注意事项。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | A nickname for identifying this application in the companion website. Changing this will restart the connection. | 用于在配套网站中标识此应用的昵称。更改后将重新启动连接。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | ABFS Workspace (Beta) | ABFS 工作区（Beta） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | API key for Arize AX | Arize AX 的 API 密钥 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | API key for Meshy 3D generation | Meshy 3D 生成功能的 API 密钥 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Administrator access (UAC) | 管理员访问权限 (UAC) | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Agent ID: | 智能体 ID： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Agent goal | 智能体目标 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Agent name | 智能体名称 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Allow Next Non-Corp Prompt | 允许下一个非公司密码提示 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Archive Workspace | 归档工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Archive project | 归档项目 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Arize API Key | Arize API 密钥 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Avoid uploading highly sensitive data and verify actions taken by your agent. Make sure you have the | 避免上传高度敏感的数据，并核实智能体执行的操作。请确保您已 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | By using this app, you agree to its | 使用此应用即表示您同意其 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Cancel Render Page Failed | 取消渲染页面失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Cancel Render Thumbnail Failed | 取消渲染缩略图失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Canvas page · display only | 画布页面 · 仅供显示 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Canvas · written by your Chief of Staff · display only | 画布 · 由您的幕僚长编写 · 仅供显示 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Change VCS in General settings, under Advanced | 请在“常规”设置的“高级”下更改 VCS | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Chief of Staff canvas | 幕僚长画布 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Chief of Staff voice mode is active | 幕僚长语音模式已启用 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Choose Jetski's Voice | 选择 Jetski 的声音 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Choose icon and color | 选择图标和颜色 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | CitC Clone | CitC 克隆 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | CitC Workspace | CitC 工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | CitC workspace paths are world-readable and permanently snapshotted. Choose a local folder outside CitC. | CitC 工作区路径对所有人可读且会永久保存快照。请选择 CitC 之外的本地文件夹。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | CitC workspace type | CitC 工作区类型 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Clear Search | 清除搜索 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Cleared Count | 已清除数量 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Close new agents popover | 关闭新建智能体弹出层 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Cog Workspace | Cog 工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Command prompt | 命令提示符 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Connected Google Drive and GitHub resources | 已连接的 Google Drive 和 GitHub 资源 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Coordinator goal | 协调器目标 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Coordinator name | 协调器名称 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Copy Trajectory ID | 复制轨迹 ID | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Could not create Cog workspace | 无法创建 Cog 工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Create Agent | 创建智能体 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Create Coordinator | 创建协调器 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Create workspace | 创建工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Current parameter: | 当前参数： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Current workspace | 当前工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Customize Global Skills | 自定义全局 Skill | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Customize your setup | 自定义您的设置 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Default (Gemini Pro) | 默认（Gemini Pro） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Default (Mendel) | 默认（Mendel） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Default Cog branch / ref | 默认 Cog 分支 / ref | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Default Cog repository | 默认 Cog 仓库 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Default workspace VCS | 默认工作区 VCS | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Delete | 删除 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Determines the markup language of the output. | 确定输出的标记语言。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Docs, Sheets, Slides, and folders | 文档、表格、幻灯片和文件夹 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Download PDF | 下载 PDF | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Dynatrace API token | Dynatrace API 令牌 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Electron (Android Desktop) | Electron（Android 桌面端） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Electron (Desktop) | Electron（桌面端） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Electron (Gemini App) | Electron（Gemini 应用） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Electron (Gemini App, Browser Enabled) | Electron（Gemini 应用，启用浏览器） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Enable browser agent | 启用浏览器智能体 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Enable terminal sandbox | 启用终端沙箱 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Environment URL | 环境 URL | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (Antigravity IDE) | 扩展程序（Antigravity IDE） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (Cider) | 扩展程序（Cider） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (Cider, remote agents) | 扩展程序（Cider，远程智能体） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (Eclipse) | 扩展程序（Eclipse） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (VS Code) | 扩展程序（VS Code） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (Visual Studio) | 扩展程序（Visual Studio） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (remote agents) | 扩展程序（远程智能体） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Extension (remote agents, enterprise) | 扩展程序（远程智能体，企业） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to create CitC clone workspace | 创建 CitC 克隆工作区失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to get all annotations | 获取所有批注失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to get annotations | 获取批注失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to load comments | 加载评论失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to load resources | 加载资源失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to read image file: | 读取图片文件失败： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to render diagram | 渲染图表失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Failed to save media: | 保存媒体失败： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Falcon MCP server URL | Falcon MCP 服务器 URL | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | File Reads | 文件读取 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | File Writes | 文件写入 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Files and resources in cloud workspaces | 云工作区中的文件和资源 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Filter plugins | 筛选插件 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | For corp passwords (such as | 对于公司密码（例如 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Fork conversation in this folder | 在此文件夹中 Fork 对话 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Fork in New Workspace | 在新工作区中 Fork | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Go to | 前往 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Google (internal) | Google（内部） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Google Antigravity Terms of Service | Google Antigravity 服务条款 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Google Privacy Policy | Google 隐私权政策 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Google3 Configuration | Google3 配置 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Google3 projects are being deprecated. Select a CitC workspace instead. | Google3 项目即将弃用。请改为选择 CitC 工作区。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Google3 projects are deprecated | Google3 项目已弃用 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Here's how uploaded files, attachments, and connected resources work in your cloud environment | 以下是上传的文件、附件和已连接资源在您的云端环境中的工作方式 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Hide Error | 隐藏错误 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | If that machine is a cloudtop, reach it via | 如果该机器是 cloudtop，请通过以下方式访问它 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | In a rush | 赶时间 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Include Jetski default customizations | 包含 Jetski 默认自定义项 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Input required | 需要输入 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Know the security risks | 了解安全风险 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Last 7 days | 最近 7 天 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Manage and delete your data anytime | 随时管理和删除您的数据 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Manage your conversations from the companion website. | 从配套网站管理您的对话。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Manifest Changes | 清单变更 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Mermaid diagram | Mermaid 图表 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Meshy API Key | Meshy API 密钥 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | New Conversation Button | 新建对话按钮 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | New Custom Workspace | 新建自定义工作区 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | New Personal Agent | 新建个人智能体 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | New Side Question | 新建支线提问 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | New Team Agent | 新建团队智能体 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | New chats will be grouped by workspace. | 新对话将按工作区分组。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Not Found | 未找到 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Not suitable for Best-of-N | 不适合 Best-of-N | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Open Blame in Code Search | 在代码搜索中打开 Blame | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Open Trajectory Debug View | 打开轨迹调试视图 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Open in Cider | 在 Cider 中打开 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Open in Code Search | 在代码搜索中打开 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Optional branch or ref used when creating a new Cog workspace (defaults to main if unset). | 创建新 Cog 工作区时使用的可选分支或 ref（未设置时默认为 main）。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Orchestrator | 编排器 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Password Prompt Blocked | 密码提示已被拦截 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Platform Token | 平台令牌 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Previous chats live under a deprecated Google3 Project | 之前的对话位于已弃用的 Google3 项目下 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Privacy Notice | 隐私声明 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Privacy Settings | 隐私设置 | ui/main.js（扫描外补充：动态模板字符串） | ai-reviewed |
| [ ] | Prohibited Use Policy | 禁止使用政策 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Project 4K interface without developer tooling. | 不含开发者工具的 Project 4K 界面。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Prompt too simple | 提示词过于简单 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Recent Files | 最近的文件 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Refresh gcert Credentials | 刷新 gcert 凭据 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Render display math flush left. | 将独立数学公式左对齐渲染。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Render display math in leqno style (left-justified tags). | 以 leqno 样式（左对齐标签）渲染独立数学公式。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Render failed | 渲染失败 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Run terminal commands with sandbox restrictions. | 在沙箱限制下运行终端命令。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Search Google Drive | 搜索 Google Drive | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Select the workspace type that will be used for new conversations started with the New Workspace option. | 选择使用“新建工作区”选项启动的新对话所采用的工作区类型。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Sensitive action confirmation | 敏感操作确认 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Show Error | 显示错误 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Show all ( | 显示全部（ | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Something went wrong! | 出了点问题！ | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Stay up to date. | 保持最新状态。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Step Type | 步骤类型 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Stored and mounted in your cloud environment | 已存储并挂载到您的云端环境 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Stream error | 流错误 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Sync JJ worktrees to head | 将 JJ 工作树同步到 head | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Sync newly created JJ worktrees to head when starting a conversation. | 开始对话时将新建的 JJ 工作树同步到 head。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | System Settings | 系统设置 | ui/main.js（扫描外补充：动态模板字符串） | ai-reviewed |
| [ ] | Target text in PDF... | PDF 中的目标文本… | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Telemetry is disabled for enterprise and Google Cloud plans. | 企业版和 Google Cloud 方案已停用遥测。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Terminal window | 终端窗口 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Terms and Privacy: | 条款与隐私： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Terms and privacy: | 条款与隐私： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Terms of Service | 服务条款 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | The full developer experience. | 完整的开发者体验。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | There was an error with your authentication. To log in, click | 您的身份验证出错。要登录，请点击 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | This is a CitC workspace (Fig share) | 这是一个 CitC 工作区（Fig 共享） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | This side question isn't available in this conversation. | 此支线提问在此对话中不可用。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | To use the agent, please login | 要使用智能体，请登录 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Too many surveys | 问卷过多 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Trajectory Debug View | 轨迹调试视图 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Trajectory ID: | 轨迹 ID： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Trajectory Stats | 轨迹统计 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | True changes vs the parent workspace | 与父工作区相比的实际变更 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Uploaded files and connected resources are mounted in your cloud environment. | 上传的文件和已连接资源已挂载到您的云端环境。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Use full VCS clones for Best of N | 为 Best of N 使用完整 VCS 克隆 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | VCS used when creating a new workspace, including workspaces generated based off your initial prompt. | 创建新工作区（包括根据初始提示词生成的工作区）时使用的 VCS。 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Verify agent actions | 验证智能体操作 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | View Debug | 查看调试信息 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Voice recording is unavailable while the Chief of Staff mic is on | 幕僚长麦克风开启时无法录音 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Waiting for approval to grant administrator access | 等待批准授予管理员访问权限 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Waiting for you to approve computer app access | 等待您批准电脑应用访问权限 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Waiting for you to confirm a sensitive action | 等待您确认敏感操作 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop) | Web（桌面端） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, PWA) | Web（桌面端，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, remote agents) | Web（桌面端，远程智能体） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, remote agents, PWA) | Web（桌面端，远程智能体，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, remote agents, enterprise) | Web（桌面端，远程智能体，企业） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, remote agents, enterprise, PWA) | Web（桌面端，远程智能体，企业，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, remote control) | Web（桌面端，远程控制） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (desktop, remote control, PWA) | Web（桌面端，远程控制，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile) | Web（移动端） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, PWA) | Web（移动端，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, remote agents) | Web（移动端，远程智能体） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, remote agents, PWA) | Web（移动端，远程智能体，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, remote agents, enterprise) | Web（移动端，远程智能体，企业） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, remote agents, enterprise, PWA) | Web（移动端，远程智能体，企业，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, remote control) | Web（移动端，远程控制） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Web (mobile, remote control, PWA) | Web（移动端，远程控制，PWA） | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | What should this agent accomplish? | 这个智能体应完成什么任务？ | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | What should this coordinator accomplish? | 这个协调器应完成什么任务？ | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Write a comment... | 写一条评论… | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | You can change this in | 您可以在此处更改： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Your CrowdStrike Falcon MCP server URL | 您的 CrowdStrike Falcon MCP 服务器 URL | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | Your Dynatrace environment URL | 您的 Dynatrace 环境 URL | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | e.g. Release helper | 例如：发布助手 | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |
| [ ] | ⚠️ Failed to render Mermaid diagram: | ⚠️ 渲染 Mermaid 图表失败： | ui/main.js（Hub 渲染包 createElement 子节点/属性/数据表） | ai-reviewed |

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

