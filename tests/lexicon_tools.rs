// tests/lexicon_tools.rs v2.0.0
// 词库人工终审工具（review-lexicon）与 M4 边界静态审计（audit-boundaries）工具测试。

use antigravity_cn::audit::{audit_boundaries, render_audit_text, CATEGORIES, HOOK_NEEDLES};
use antigravity_cn::review_lexicon::{
    build_review_data, render_review_markdown, sample_entries, ReviewOptions,
};
use serde_json::Value;
use std::path::Path;
use std::process::Command;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn keys_of(entries: &[Value]) -> Vec<String> {
    entries
        .iter()
        .map(|entry| {
            entry
                .get("key")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

#[test]
fn review_data_counts_and_status() {
    let data = build_review_data(root()).expect("加载词库失败");
    assert_eq!(data.main_entries.len(), 270);
    assert_eq!(data.renderer_entries.len(), 197);
    assert_eq!(data.main_status.get("ai-reviewed").copied(), Some(230));
    assert_eq!(data.main_status.get("reviewed").copied(), Some(40));
    assert_eq!(data.renderer_status.get("ai-reviewed").copied(), Some(157));
    assert_eq!(data.renderer_status.get("reviewed").copied(), Some(40));
    assert!(data.glossary_terms.len() >= 30);
    let sum: usize = data.glossary_status.values().sum();
    assert_eq!(sum, data.glossary_terms.len());
}

#[test]
fn sampling_is_reproducible_and_zero_means_all_sorted() {
    let data = build_review_data(root()).unwrap();
    let a = keys_of(&sample_entries(&data.main_entries, 8, 2026_1226));
    let b = keys_of(&sample_entries(&data.main_entries, 8, 2026_1226));
    assert_eq!(a, b);
    assert_eq!(a.len(), 8);
    let mut unique = a.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 8);
    let all = sample_entries(&data.main_entries, 0, 2026_1226);
    assert_eq!(all.len(), data.main_entries.len());
    let keys = keys_of(&all);
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
}

#[test]
fn markdown_has_review_checkbox_and_module_filter() {
    let data = build_review_data(root()).unwrap();
    let options = ReviewOptions {
        kind: "main".to_string(),
        module: Some("wsl".to_string()),
        sample: 0,
        seed: 1,
        ..Default::default()
    };
    let wsl = render_review_markdown(&data, &options);
    assert!(wsl.contains("主进程词库（main.json）抽样 5 / 5 条"));
    assert!(wsl.contains("| [ ] | `wsl."));
    assert!(!wsl.contains("渲染层词库"));
    assert!(!wsl.contains("术语表"));
    assert!(wsl.contains("模块 wsl：5 条"));
    let none_options = ReviewOptions {
        kind: "renderer".to_string(),
        status: Some("reviewed".to_string()),
        sample: 5,
        ..Default::default()
    };
    let none = render_review_markdown(&data, &none_options);
    assert!(none.contains("渲染层词库（renderer-extra.json）抽样 5 / 40 条"));
    assert!(none.contains("| [ ] | "));
}

#[test]
fn audit_covers_all_static_categories_and_hooks() {
    let report = audit_boundaries(root()).expect("审计失败");
    assert_eq!(report["scope"], "static-only");
    assert_eq!(
        report["categories"].as_array().unwrap().len(),
        CATEGORIES.len()
    );
    assert_eq!(
        report["hooks"].as_array().unwrap().len(),
        HOOK_NEEDLES.len()
    );
    assert_eq!(
        report["summary"]["categoriesCovered"],
        report["summary"]["categoriesTotal"]
    );
    assert_eq!(
        report["summary"]["hooksOk"],
        report["summary"]["hooksTotal"]
    );
    assert_eq!(report["summary"]["passed"], true);
    assert_eq!(report["summary"]["unreviewedEntries"], 387);
    for category in report["categories"].as_array().unwrap() {
        assert!(category["total"].as_u64().unwrap() > 0);
        assert_eq!(category["translated"], category["total"]);
    }
    let wsl_total = report["categories"]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item["id"] == "wsl")
        .unwrap()["total"]
        .as_u64()
        .unwrap();
    assert!(wsl_total >= 5);
    let text = render_audit_text(&report);
    assert!(text.contains("通过"));
    assert!(text.contains("13/13 存在"));
    assert!(text.contains("不代表真实桌面交互验收"));
}

#[test]
fn binary_json_outputs_for_review_and_audit() {
    let exe = env!("CARGO_BIN_EXE_agcn");
    let review = Command::new(exe)
        .args([
            "review-lexicon",
            "--kind",
            "glossary",
            "--sample",
            "3",
            "--format",
            "json",
        ])
        .output()
        .expect("运行 review-lexicon 失败");
    assert!(
        review.status.success(),
        "{}",
        String::from_utf8_lossy(&review.stderr)
    );
    let parsed: Value = serde_json::from_slice(&review.stdout).expect("输出应为合法 JSON");
    assert_eq!(parsed["options"]["kind"], "glossary");
    assert_eq!(parsed["options"]["sample"], 3);
    assert!(
        parsed["data"]["glossary"]["terms"]
            .as_array()
            .unwrap()
            .len()
            >= 30
    );

    let audit = Command::new(exe)
        .args(["audit-boundaries", "--json"])
        .output()
        .expect("运行 audit-boundaries 失败");
    assert!(
        audit.status.success(),
        "{}",
        String::from_utf8_lossy(&audit.stderr)
    );
    let report: Value = serde_json::from_slice(&audit.stdout).expect("输出应为合法 JSON");
    assert_eq!(report["summary"]["passed"], true);
    assert_eq!(
        report["hooks"].as_array().unwrap().len(),
        report["summary"]["hooksTotal"].as_u64().unwrap() as usize
    );
}
