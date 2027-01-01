// src/official_check.rs v2.0.3
// 官方 zh-CN.json / en.json 键变化检测（T-LOC-06）：只读比对，不改写、不打包、不分发官方词条。
// 对照 whitelist.officialCovered 报告受影响的自定义覆盖项，并提示已被官方覆盖的 renderer-extra 条目。

use crate::errors::PatchError;
use crate::official_check_io::{
    load_covered, load_renderer_extra_keys, parse_official_messages, CoveredEntry,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdIssue {
    pub official_id: String,
    pub reason: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AffectedEntry {
    pub en: String,
    pub official_ids: Vec<String>,
    pub issues: Vec<IdIssue>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficialCheckReport {
    pub checked_entries: usize,
    pub checked_ids: usize,
    pub en_keys: usize,
    pub zh_keys: usize,
    pub affected_entries: Vec<AffectedEntry>,
    pub newly_covered: Vec<String>,
}

fn check_entry(
    entry: &CoveredEntry,
    en: &BTreeMap<String, String>,
    zh: &BTreeMap<String, String>,
) -> Vec<IdIssue> {
    let mut issues = Vec::new();
    for id in &entry.official_ids {
        let en_msg = en.get(id);
        let zh_msg = zh.get(id);
        let issue = match (en_msg, zh_msg) {
            (None, None) => Some((
                "missing-key",
                "en.json 与 zh-CN.json 均无此消息 ID".to_string(),
            )),
            (None, Some(_)) => Some(("missing-en", "en.json 缺少此消息 ID".to_string())),
            (Some(_), None) => Some(("missing-zh", "zh-CN.json 缺少此消息 ID".to_string())),
            (Some(_), Some(text)) if text.trim().is_empty() => {
                Some(("missing-zh", "zh-CN.json 中 message 为空".to_string()))
            }
            (Some(actual), Some(_)) if *actual != entry.en => Some((
                "en-changed",
                format!(
                    "en.json 英文已变为「{actual}」，与白名单 en「{}」不一致",
                    entry.en
                ),
            )),
            _ => None,
        };
        if let Some((reason, detail)) = issue {
            issues.push(IdIssue {
                official_id: id.clone(),
                reason: reason.to_string(),
                detail,
            });
        }
    }
    issues
}

pub fn check_official_locales(
    root: &Path,
    en_text: &str,
    zh_text: &str,
) -> Result<OfficialCheckReport, PatchError> {
    let covered = load_covered(root)?;
    let extra_keys = load_renderer_extra_keys(root)?;
    let en = parse_official_messages(en_text, "官方 en.json")?;
    let zh = parse_official_messages(zh_text, "官方 zh-CN.json")?;

    let checked_ids: usize = covered.iter().map(|entry| entry.official_ids.len()).sum();
    let mut affected_entries = Vec::new();
    for entry in &covered {
        let issues = check_entry(entry, &en, &zh);
        if !issues.is_empty() {
            affected_entries.push(AffectedEntry {
                en: entry.en.clone(),
                official_ids: entry.official_ids.clone(),
                issues,
            });
        }
    }

    // 官方英文已出现与补充词库相同的原文：提示可评估迁入 officialCovered，避免重复翻译。
    let covered_en: BTreeSet<&str> = covered.iter().map(|entry| entry.en.as_str()).collect();
    let official_en: BTreeSet<&str> = en.values().map(String::as_str).collect();
    let mut newly_covered: BTreeSet<String> = BTreeSet::new();
    for key in &extra_keys {
        if !covered_en.contains(key.as_str()) && official_en.contains(key.as_str()) {
            newly_covered.insert(key.clone());
        }
    }

    Ok(OfficialCheckReport {
        checked_entries: covered.len(),
        checked_ids,
        en_keys: en.len(),
        zh_keys: zh.len(),
        affected_entries,
        newly_covered: newly_covered.into_iter().collect(),
    })
}

pub fn render_official_report(report: &OfficialCheckReport) -> String {
    let mut out = String::new();
    if report.affected_entries.is_empty() {
        out.push_str("官方词条检测通过：未发现受影响的 officialCovered 覆盖项。\n");
    } else {
        out.push_str(&format!(
            "官方词条变化影响 {} 个 officialCovered 覆盖项：\n",
            report.affected_entries.len()
        ));
        for entry in &report.affected_entries {
            out.push_str(&format!("  - 「{}」\n", entry.en));
            for issue in &entry.issues {
                out.push_str(&format!(
                    "      {}（{}）：{}\n",
                    issue.official_id, issue.reason, issue.detail
                ));
            }
        }
    }
    out.push_str(&format!(
        "检查覆盖项：{} 个 / 消息 ID：{} 个；en.json {} 键、zh-CN.json {} 键\n",
        report.checked_entries, report.checked_ids, report.en_keys, report.zh_keys
    ));
    if !report.newly_covered.is_empty() {
        out.push_str(&format!(
            "提示：{} 条 renderer-extra 词条已被新版官方 en.json 覆盖，可评估迁入 officialCovered：\n",
            report.newly_covered.len()
        ));
        for key in &report.newly_covered {
            out.push_str(&format!("  - {key}\n"));
        }
    }
    out
}
