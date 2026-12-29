// src/check_version.rs v2.0.0
// 版本单一来源一致性检查：VERSION 与 Cargo.toml 为基准，核对 README 徽章、CHANGELOG 版本小节与关键文档版本口径。

use regex::Regex;
use std::fs;
use std::path::Path;

fn read(root: &Path, rel: &str) -> Result<String, String> {
    fs::read_to_string(root.join(rel)).map_err(|err| format!("无法读取 {rel}：{err}"))
}

pub fn check_version(root: &Path) -> Result<String, Vec<String>> {
    let mut failures: Vec<String> = Vec::new();
    let mut expect = |condition: bool, message: String| {
        if !condition {
            failures.push(message);
        }
    };

    let version = match read(root, "VERSION") {
        Ok(text) => text.trim().to_string(),
        Err(err) => return Err(vec![err]),
    };
    let semver = Regex::new(r"^\d+\.\d+\.\d+$").expect("semver 正则恒合法");
    expect(
        semver.is_match(&version),
        format!("VERSION 不是合法语义版本：{version}"),
    );

    if let Ok(cargo) = read(root, "Cargo.toml") {
        expect(
            cargo.contains(&format!("version = \"{version}\"")),
            format!("Cargo.toml version 与 VERSION（{version}）不一致"),
        );
    } else {
        expect(false, "缺少 Cargo.toml".to_string());
    }

    let readme = read(root, "README.md").unwrap_or_default();
    expect(
        readme.contains(&format!("version-{version}-")),
        format!("README.md 版本徽章未同步 {version}"),
    );
    expect(
        readme.contains(&format!("## 当前状态（`{version}`")),
        format!("README.md 当前状态标题未标注 {version}"),
    );

    let changelog = read(root, "CHANGELOG.md").unwrap_or_default();
    expect(
        changelog.contains(&format!("## [{version}]")),
        format!("CHANGELOG.md 缺少 [{version}] 小节"),
    );

    let install_deploy = read(root, "docs/install-deploy.md").unwrap_or_default();
    expect(
        install_deploy.contains(&format!("\"toolVersion\": \"{version}\"")),
        format!("docs/install-deploy.md 清单示例 toolVersion 未同步 {version}"),
    );
    expect(
        install_deploy.contains(&format!("查看工具版本（{version}）")),
        format!("docs/install-deploy.md CLI 版本示例未同步 {version}"),
    );

    let usage = read(root, "docs/usage.md").unwrap_or_default();
    expect(
        usage.contains(&format!("（当前 `{version}`）")),
        format!("docs/usage.md --version 示例未同步 {version}"),
    );

    let architecture = read(root, "docs/architecture.md").unwrap_or_default();
    expect(
        architecture.contains(&format!("\"toolVersion\": \"{version}\"")),
        format!("docs/architecture.md 清单示例 toolVersion 未同步 {version}"),
    );

    let ci = read(root, ".github/workflows/ci.yml").unwrap_or_default();
    expect(
        ci.contains("build-patch"),
        "CI 缺少补丁构建门禁 build-patch".to_string(),
    );
    expect(
        ci.contains("cargo test"),
        "CI 缺少 cargo test 测试步骤".to_string(),
    );
    expect(
        ci.contains("actions/upload-artifact@v4"),
        "CI 缺少构建产物上传步骤".to_string(),
    );

    let release = read(root, ".github/workflows/release.yml").unwrap_or_default();
    expect(
        release.contains("softprops/action-gh-release@v2"),
        "标签发布工作流缺少 Release 资产上传步骤".to_string(),
    );

    if failures.is_empty() {
        Ok(version)
    } else {
        failures.sort();
        Err(failures)
    }
}
