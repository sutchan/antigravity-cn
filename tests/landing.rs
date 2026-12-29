// tests/landing.rs v2.0.0
// Vercel 落地页静态资源与配置检查：确保可零构建部署、版本一致、安全头齐备且无外部资源依赖。

use antigravity_cn::js_sanity::check_js_balance;
use serde_json::Value;
use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|_| panic!("读取 {rel} 失败"))
}

#[test]
fn vercel_config_points_to_landing_with_clean_urls_and_security_headers() {
    let config: Value =
        serde_json::from_str(&read("vercel.json")).expect("vercel.json 应为合法 JSON");
    assert_eq!(config["outputDirectory"], "landing");
    assert_eq!(config["cleanUrls"], true);
    assert_eq!(config["trailingSlash"], false);
    let headers = config["headers"].as_array().expect("headers 应为数组");
    assert!(!headers.is_empty());
    let header_text = serde_json::to_string(headers).unwrap();
    assert!(header_text.contains("Content-Security-Policy"));
    assert!(header_text.contains("default-src 'self'"));
    assert!(header_text.contains("X-Content-Type-Options"));
    assert!(header_text.contains("Referrer-Policy"));
}

#[test]
fn landing_page_contains_semantics_version_and_rust_commands() {
    let html = read("landing/index.html");
    let version = read("VERSION").trim().to_string();
    assert!(html
        .trim_start()
        .to_lowercase()
        .starts_with("<!doctype html>"));
    assert!(html.contains("<html lang=\"zh-CN\">"));
    assert!(html.contains("<main id=\"main\">"));
    assert!(html.contains("<footer class=\"site-footer\""));
    assert!(
        html.contains(&format!("v{version}")),
        "落地页版本未同步 {version}"
    );
    assert!(html.contains("agcn install --mode full"));
    assert!(html.contains("agcn diagnose"));
    assert!(html.contains("agcn uninstall"));
    assert!(html.contains("非官方"));
    assert!(html.contains("https://github.com/sutchan/antigravity-cn"));
    for asset in ["./styles.css", "./app.js"] {
        assert!(html.contains(asset), "入口页面缺少资源引用：{asset}");
        let name = asset.trim_start_matches("./");
        assert!(
            root().join("landing").join(name).is_file(),
            "缺少静态资源：{asset}"
        );
    }
}

#[test]
fn landing_assets_have_no_external_dependencies_and_valid_js_structure() {
    let html = read("landing/index.html");
    let css = read("landing/styles.css");
    let js = read("landing/app.js");
    let combined = format!("{html}\n{css}\n{js}");
    let mut urls: Vec<&str> = Vec::new();
    let mut rest = combined.as_str();
    while let Some(index) = rest.find("http://").or_else(|| rest.find("https://")) {
        let tail = &rest[index..];
        let end = tail
            .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '<' || c == '>')
            .unwrap_or(tail.len());
        urls.push(&tail[..end]);
        rest = &tail[end..];
    }
    for url in &urls {
        assert!(
            url.starts_with("https://github.com/sutchan/antigravity-cn"),
            "存在非 GitHub 外链：{url}"
        );
    }
    assert!(!html.contains("src=\"http"));
    assert!(!html.contains("src='http"));
    check_js_balance(&js).expect("landing/app.js 结构应合法");
    assert!(js.contains("data-copy"));
    assert!(js.contains("navigator.clipboard"));
}
