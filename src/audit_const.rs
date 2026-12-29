// src/audit_const.rs v2.0.1
// 边界静态审计的类别定义与注入符号清单（数据常量）。

pub struct Category {
    pub id: &'static str,
    pub label: &'static str,
    pub task_refs: &'static str,
    pub dict: &'static str,
    pub modules: Option<&'static [&'static str]>,
    pub en_pattern: Option<&'static str>,
}

pub const CATEGORIES: &[Category] = &[
    Category {
        id: "system-dialogs",
        label: "系统对话框（退出/更新/错误/文件选择）",
        task_refs: "T-SHELL-01/02/03/07",
        dict: "main",
        modules: Some(&["main", "ipc", "updater"]),
        en_pattern: None,
    },
    Category {
        id: "tray-notification",
        label: "托盘与系统通知",
        task_refs: "T-SHELL-04",
        dict: "main",
        modules: Some(&["tray", "computer"]),
        en_pattern: None,
    },
    Category {
        id: "ssh-prompts",
        label: "SSH 提示与错误",
        task_refs: "T-SHELL-06",
        dict: "main",
        modules: Some(&["ssh-prompts"]),
        en_pattern: None,
    },
    Category {
        id: "remote-disconnected",
        label: "远程连接与断连页",
        task_refs: "T-SHELL-06",
        dict: "main",
        modules: Some(&["remote", "remote-error", "disconnected"]),
        en_pattern: None,
    },
    Category {
        id: "device-auth-security",
        label: "设备授权/WebAuthn/证书安全弹窗",
        task_refs: "T-SHELL-06",
        dict: "main",
        modules: Some(&["deviceChooser", "webauthn", "popup-security"]),
        en_pattern: None,
    },
    Category {
        id: "wsl",
        label: "WSL 菜单与警告",
        task_refs: "T-MENU-03",
        dict: "main",
        modules: Some(&["wsl"]),
        en_pattern: None,
    },
    Category {
        id: "auxiliary-pages",
        label: "向导/启动页/自绘窗口按钮/WebView 权限",
        task_refs: "T-SHELL-05",
        dict: "main",
        modules: Some(&["wizard", "splash", "windowControls", "webview"]),
        en_pattern: None,
    },
    Category {
        id: "settings-language-static",
        label: "设置/语言/更新类渲染层文案（静态词条）",
        task_refs: "T-I18N-02/03/04",
        dict: "renderer",
        modules: None,
        en_pattern: Some("language|restart|update|setting|sign in|feedback"),
    },
];

pub const HOOK_NEEDLES: &[(&str, &str, &str)] = &[
    (
        "dialog-showErrorBox",
        "runtime/main-shell.js",
        "showErrorBox",
    ),
    (
        "dialog-showMessageBox",
        "runtime/main-shell.js",
        "\"showMessageBox\"",
    ),
    (
        "dialog-showMessageBoxSync",
        "runtime/main-shell.js",
        "\"showMessageBoxSync\"",
    ),
    (
        "dialog-showOpenDialog",
        "runtime/main-shell.js",
        "\"showOpenDialog\"",
    ),
    (
        "dialog-showSaveDialog",
        "runtime/main-shell.js",
        "\"showSaveDialog\"",
    ),
    (
        "web-contents-created",
        "runtime/main-shell.js",
        "web-contents-created",
    ),
    (
        "data-url-translate",
        "runtime/main-shell.js",
        "translateDataUrl",
    ),
    (
        "executeJavaScript-status",
        "runtime/main-shell.js",
        "translateStatusCode",
    ),
    (
        "menu-buildFromTemplate",
        "runtime/main-menu.js",
        "Menu.buildFromTemplate",
    ),
    (
        "menu-setApplicationMenu",
        "runtime/main-menu.js",
        "Menu.setApplicationMenu",
    ),
    (
        "tray-setToolTip",
        "runtime/main-menu.js",
        "proto.setToolTip",
    ),
    (
        "tray-setContextMenu",
        "runtime/main-menu.js",
        "proto.setContextMenu",
    ),
    (
        "menu-apply-after-setup",
        "runtime/main-menu.js",
        "applyApplicationMenu",
    ),
];
