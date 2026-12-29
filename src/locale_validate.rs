// src/locale_validate.rs v2.0.0
// 词库校验：补充词库（渲染层/主进程）、术语表与白名单的结构、占位符、重复项与译文完整性。
// 原 scripts/validate-locales.mjs + locale-checks.mjs + whitelist-checks.mjs 的 Rust 合并实现。

use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;

pub const FILE_RENDERER: &str = "renderer-extra.json";
pub const FILE_MAIN: &str = "main.json";
pub const FILE_GLOSSARY: &str = "glossary.json";
pub const FILE_WHITELIST: &str = "whitelist.json";

pub const DICT_STATUS: [&str; 2] = ["ai-reviewed", "reviewed"];
pub const GLOSSARY_STATUS: [&str; 3] = ["official", "ai-reviewed", "reviewed"];

fn han_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\p{Han}").expect("汉字正则恒合法"))
}

fn placeholder_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{([A-Za-z_][A-Za-z0-9_]*)\}").expect("占位符正则恒合法"))
}

fn forbidden_ctrl_re(allow_newline: bool) -> &'static Regex {
    static WITH_NEWLINE: OnceLock<Regex> = OnceLock::new();
    static WITHOUT_NEWLINE: OnceLock<Regex> = OnceLock::new();
    if allow_newline {
        WITH_NEWLINE.get_or_init(|| {
            Regex::new(r"[\u{0000}-\u{0008}\u{000B}\u{000C}\u{000E}-\u{001F}\u{007F}\u{202A}-\u{202E}\u{2066}-\u{2069}]")
                .expect("控制字符正则恒合法")
        })
    } else {
        WITHOUT_NEWLINE.get_or_init(|| {
            Regex::new(r"[\u{0000}-\u{0008}\u{000A}\u{000B}\u{000C}\u{000E}-\u{001F}\u{007F}\u{202A}-\u{202E}\u{2066}-\u{2069}]")
                .expect("控制字符正则恒合法")
        })
    }
}

fn key_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z][A-Za-z0-9]*(\.[A-Za-z0-9]+)+$").expect("key 正则恒合法"))
}

fn date_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\d{4}-\d{2}-\d{2}$").expect("日期正则恒合法"))
}

fn is_non_empty_string(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_str)
        .map(|text| !text.trim().is_empty())
        .unwrap_or(false)
}

fn is_plain_object(value: &Value) -> bool {
    value.is_object()
}

fn js_str(value: Option<&Value>) -> String {
    match value {
        Some(v) => serde_json::to_string(v).unwrap_or_else(|_| "null".to_string()),
        None => "undefined".to_string(),
    }
}

fn placeholder_set(text: &str) -> Vec<String> {
    let mut set: BTreeSet<String> = BTreeSet::new();
    for caps in placeholder_re().captures_iter(text) {
        if let Some(m) = caps.get(1) {
            set.insert(m.as_str().to_string());
        }
    }
    set.into_iter().collect()
}

fn check_placeholders(
    file: &str,
    label: &str,
    en: &str,
    zh: &str,
    fail: &mut dyn FnMut(&str, String),
) {
    let a = placeholder_set(en).join(",");
    let b = placeholder_set(zh).join(",");
    if a != b {
        fail(file, format!("{label} 占位符集合不一致：en=[{a}] zh=[{b}]"));
    }
}

fn check_forbidden_control(
    file: &str,
    label: &str,
    text: &str,
    allow_newline: bool,
    fail: &mut dyn FnMut(&str, String),
) {
    if forbidden_ctrl_re(allow_newline).is_match(text) {
        fail(file, format!("{label} 含非法控制字符"));
    }
}

fn check_header(
    file: &str,
    doc: &Value,
    kind: Option<&str>,
    fail: &mut dyn FnMut(&str, String),
) -> bool {
    if !is_plain_object(doc) {
        fail(file, "顶层必须是对象".to_string());
        return false;
    }
    let schema = doc.get("schemaVersion");
    if schema.and_then(Value::as_u64) != Some(1) {
        fail(
            file,
            format!("schemaVersion 应为 1（当前 {}）", js_str(schema)),
        );
    }
    let locale = doc.get("locale");
    if locale.and_then(Value::as_str) != Some("zh-CN") {
        fail(
            file,
            format!("locale 应为 zh-CN（当前 {}）", js_str(locale)),
        );
    }
    if let Some(kind) = kind {
        let actual = doc.get("kind");
        if actual.and_then(Value::as_str) != Some(kind) {
            fail(file, format!("kind 应为 {kind}（当前 {}）", js_str(actual)));
        }
    }
    if !is_non_empty_string(doc.get("baseline")) && !is_non_empty_string(doc.get("description")) {
        fail(file, "缺少 baseline/description".to_string());
    }
    let updated_at = doc.get("updatedAt");
    let updated_ok = updated_at
        .and_then(Value::as_str)
        .map(|text| date_re().is_match(text))
        .unwrap_or(false);
    if !updated_ok {
        fail(
            file,
            format!("updatedAt 应为 YYYY-MM-DD（当前 {}）", js_str(updated_at)),
        );
    }
    true
}

pub fn check_dictionary(
    file: &str,
    doc: &Value,
    kind: &str,
    require_cjk_or_uppercase: bool,
    allow_same: &dyn Fn(&Value) -> bool,
    fail: &mut dyn FnMut(&str, String),
) -> Vec<Value> {
    if !check_header(file, doc, Some(kind), fail) {
        return Vec::new();
    }
    if !is_non_empty_string(doc.get("description")) {
        fail(file, "缺少 description".to_string());
    }
    let entries = match doc.get("entries").and_then(Value::as_array) {
        Some(entries) if !entries.is_empty() => entries,
        _ => {
            fail(file, "entries 必须为非空数组".to_string());
            return Vec::new();
        }
    };
    let is_renderer = kind == "renderer-extra";
    let mut seen_keys: HashSet<String> = HashSet::new();
    let mut seen_en: HashSet<String> = HashSet::new();
    let mut cleaned = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let key_prefix = entry
            .get("key")
            .and_then(Value::as_str)
            .filter(|key| !key.is_empty())
            .map(|key| format!("({key})"))
            .unwrap_or_default();
        let label = format!("entries[{index}]{key_prefix}");
        if !is_plain_object(entry) {
            fail(file, format!("{label} 不是对象"));
            continue;
        }
        let key_value = entry.get("key");
        let key_str = key_value.and_then(Value::as_str);
        if !is_non_empty_string(key_value) {
            fail(file, format!("{label} key 不能为空"));
        } else if let Some(key) = key_str {
            if key != key.trim() {
                fail(file, format!("{label} key 不能含首尾空白"));
            }
            if is_renderer {
                if key_re().is_match(key) {
                    fail(
                        file,
                        format!("{label} 渲染层 key 应为英文原文而不是点分标识"),
                    );
                }
                if key.contains('\n') {
                    fail(file, format!("{label} key 不能含换行"));
                }
            } else if !key_re().is_match(key) {
                fail(
                    file,
                    format!("{label} 主进程 key 应为点分标识（如 menu.newWindow）"),
                );
            }
            if !seen_keys.insert(key.to_string()) {
                fail(file, format!("{label} key 重复"));
            }
        }
        let en_value = entry.get("en");
        let en_str = en_value.and_then(Value::as_str);
        if !is_non_empty_string(en_value) {
            fail(file, format!("{label} en 不能为空"));
        } else if let Some(en) = en_str {
            if is_renderer {
                if key_str != Some(en) {
                    fail(file, format!("{label} 渲染层 key 必须等于 en 原文"));
                }
                if en != en.trim() {
                    fail(file, format!("{label} en 不能含首尾空白"));
                }
                if en.contains('\n') {
                    fail(file, format!("{label} en 不能含换行"));
                }
                if !seen_en.insert(en.to_string()) {
                    fail(file, format!("{label} en 重复"));
                }
            }
            check_forbidden_control(file, &format!("{label}.en"), en, !is_renderer, fail);
        }
        let zh_value = entry.get("zh");
        let zh_str = zh_value.and_then(Value::as_str);
        if !is_non_empty_string(zh_value) {
            fail(file, format!("{label} zh 不能为空"));
        } else if let Some(zh) = zh_str {
            check_forbidden_control(file, &format!("{label}.zh"), zh, true, fail);
            if zh.contains("${") {
                fail(file, format!("{label}.zh 含未转换的 ${{}} 占位符"));
            }
            if zh.contains("...") {
                fail(file, format!("{label}.zh 省略号应统一为 …"));
            }
        }
        if !is_non_empty_string(entry.get("module")) {
            fail(file, format!("{label} module 不能为空"));
        }
        if !is_non_empty_string(entry.get("location")) {
            fail(file, format!("{label} location 不能为空"));
        }
        if !entry.get("note").map(Value::is_string).unwrap_or(false) {
            fail(file, format!("{label} note 必须为字符串（可为空）"));
        }
        let status = entry.get("status");
        let status_ok = status
            .and_then(Value::as_str)
            .map(|s| DICT_STATUS.contains(&s))
            .unwrap_or(false);
        if !status_ok {
            fail(
                file,
                format!(
                    "{label} status 非法：{}（允许 {}）",
                    js_str(status),
                    DICT_STATUS.join("/")
                ),
            );
        }
        if is_non_empty_string(en_value) && is_non_empty_string(zh_value) {
            let en = en_str.unwrap_or_default();
            let zh = zh_str.unwrap_or_default();
            if en.contains("${") {
                fail(file, format!("{label}.en 含未转换的 ${{}} 占位符"));
            }
            check_placeholders(file, &label, en, zh, fail);
            if en.trim() == zh.trim() {
                if !allow_same(entry) {
                    fail(
                        file,
                        format!("{label} 译文与英文相同且未列入白名单 sameAsEnAllowed"),
                    );
                }
            } else if require_cjk_or_uppercase {
                // 去掉占位符后若仍含英文小写且完全没有中文，视为明显未翻译
                let stripped = placeholder_re().replace_all(zh, "");
                if stripped.chars().any(|c| c.is_ascii_alphabetic())
                    && stripped.chars().any(|c| c.is_ascii_lowercase())
                    && !han_re().is_match(zh)
                {
                    fail(
                        file,
                        format!("{label} 疑似未翻译：译文含英文小写且不含中文"),
                    );
                }
            }
        }
        cleaned.push(entry.clone());
    }
    cleaned
}

pub fn check_glossary(doc: &Value, fail: &mut dyn FnMut(&str, String)) -> Vec<Value> {
    let file = FILE_GLOSSARY;
    if !check_header(file, doc, None, fail) {
        return Vec::new();
    }
    if !is_non_empty_string(doc.get("source")) {
        fail(file, "缺少 source".to_string());
    }
    match doc.get("conventions").and_then(Value::as_array) {
        Some(conventions) if !conventions.is_empty() => {
            for (index, item) in conventions.iter().enumerate() {
                if !is_non_empty_string(Some(item)) {
                    fail(file, format!("conventions[{index}] 不能为空"));
                }
            }
        }
        _ => fail(file, "conventions 必须为非空数组".to_string()),
    }
    let terms = match doc.get("terms").and_then(Value::as_array) {
        Some(terms) if !terms.is_empty() => terms,
        _ => {
            fail(file, "terms 必须为非空数组".to_string());
            return Vec::new();
        }
    };
    let mut seen: HashSet<String> = HashSet::new();
    for (index, term) in terms.iter().enumerate() {
        let en_prefix = term
            .get("en")
            .and_then(Value::as_str)
            .filter(|en| !en.is_empty())
            .map(|en| format!("({en})"))
            .unwrap_or_default();
        let label = format!("terms[{index}]{en_prefix}");
        if !is_plain_object(term) {
            fail(file, format!("{label} 不是对象"));
            continue;
        }
        let en_value = term.get("en");
        let en_str = en_value.and_then(Value::as_str);
        if !is_non_empty_string(en_value) {
            fail(file, format!("{label} en 不能为空"));
        } else if let Some(en) = en_str {
            if !seen.insert(en.to_string()) {
                fail(file, format!("{label} en 重复"));
            }
        }
        let zh_value = term.get("zh");
        let zh_str = zh_value.and_then(Value::as_str);
        if !is_non_empty_string(zh_value) {
            fail(file, format!("{label} zh 不能为空"));
        }
        let keep_english = term.get("keepEnglish").and_then(Value::as_bool);
        if keep_english.is_none() {
            fail(file, format!("{label} keepEnglish 必须为布尔值"));
        }
        if !is_non_empty_string(term.get("note")) {
            fail(file, format!("{label} note 不能为空"));
        }
        let status = term.get("status");
        let status_ok = status
            .and_then(Value::as_str)
            .map(|s| GLOSSARY_STATUS.contains(&s))
            .unwrap_or(false);
        if !status_ok {
            fail(file, format!("{label} status 非法：{}", js_str(status)));
        }
        if is_non_empty_string(en_value) && is_non_empty_string(zh_value) {
            let en = en_str.unwrap_or_default();
            let zh = zh_str.unwrap_or_default();
            if keep_english == Some(true) {
                if zh != en {
                    fail(file, format!("{label} keepEnglish=true 时 zh 必须等于 en"));
                }
            } else {
                if zh == en {
                    fail(file, format!("{label} 译文与英文相同且未标记 keepEnglish"));
                }
                if !han_re().is_match(zh) {
                    fail(file, format!("{label} 译文不含中文"));
                }
            }
        }
    }
    terms.clone()
}

pub fn check_whitelist(
    doc: &Value,
    renderer_entries: &[Value],
    main_entries: &[Value],
    fail: &mut dyn FnMut(&str, String),
) -> bool {
    let file = FILE_WHITELIST;
    if !check_header(file, doc, None, fail) {
        return false;
    }
    if !is_non_empty_string(doc.get("description")) {
        fail(file, "缺少 description".to_string());
    }
    let candidate_total = doc.get("candidateTotal").and_then(Value::as_u64);
    if candidate_total.map(|n| n == 0).unwrap_or(true) {
        fail(file, "candidateTotal 必须为正整数".to_string());
    }
    let renderer_set: HashSet<String> = renderer_entries
        .iter()
        .filter_map(|entry| entry.get("en").and_then(Value::as_str).map(String::from))
        .collect();
    let main_by_key: HashMap<String, String> = main_entries
        .iter()
        .filter_map(|entry| {
            let key = entry.get("key").and_then(Value::as_str)?;
            let en = entry.get("en").and_then(Value::as_str)?;
            Some((key.to_string(), en.to_string()))
        })
        .collect();

    let mut seen_across: HashMap<String, String> = HashMap::new();
    let mut claim = |category: &str, en: &str, fail: &mut dyn FnMut(&str, String)| {
        if let Some(previous) = seen_across.get(en) {
            fail(
                file,
                format!(
                    "{category} 的 en 与 {previous} 重复：{}",
                    js_str(Some(&Value::String(en.to_string())))
                ),
            );
        } else {
            seen_across.insert(en.to_string(), category.to_string());
        }
    };

    let official_covered = doc.get("officialCovered");
    if !official_covered.map(Value::is_array).unwrap_or(false) {
        fail(file, "officialCovered 必须为数组".to_string());
    } else if let Some(items) = official_covered.and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("officialCovered[{index}]");
            if !is_plain_object(item) {
                fail(file, format!("{label} 不是对象"));
                continue;
            }
            let en_value = item.get("en");
            if !is_non_empty_string(en_value) {
                fail(file, format!("{label} en 不能为空"));
            } else if let Some(en) = en_value.and_then(Value::as_str) {
                if !seen.insert(en.to_string()) {
                    fail(file, format!("{label} en 重复"));
                }
                claim("officialCovered", en, &mut *fail);
                if renderer_set.contains(en) {
                    fail(
                        file,
                        format!("{label} 与 renderer-extra 重复（官方已覆盖项不应再进补充词库）"),
                    );
                }
            }
            let ids_ok = item
                .get("officialIds")
                .and_then(Value::as_array)
                .map(|ids| {
                    !ids.is_empty()
                        && ids.iter().all(|id| {
                            id.as_str()
                                .map(|text| {
                                    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
                                })
                                .unwrap_or(false)
                        })
                })
                .unwrap_or(false);
            if !ids_ok {
                fail(
                    file,
                    format!("{label} officialIds 必须为非空数字字符串数组"),
                );
            }
            if !is_non_empty_string(item.get("note")) {
                fail(file, format!("{label} note 不能为空"));
            }
        }
    }

    let keep_english = doc.get("keepEnglish");
    if !keep_english.map(Value::is_array).unwrap_or(false) {
        fail(file, "keepEnglish 必须为数组".to_string());
    } else if let Some(items) = keep_english.and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("keepEnglish[{index}]");
            if !is_plain_object(item) {
                fail(file, format!("{label} 不是对象"));
                continue;
            }
            let en_value = item.get("en");
            if !is_non_empty_string(en_value) {
                fail(file, format!("{label} en 不能为空"));
            } else if let Some(en) = en_value.and_then(Value::as_str) {
                if !seen.insert(en.to_string()) {
                    fail(file, format!("{label} en 重复"));
                }
                claim("keepEnglish", en, &mut *fail);
                if renderer_set.contains(en) {
                    fail(file, format!("{label} 不应同时出现在 renderer-extra"));
                }
            }
            if item.get("category").and_then(Value::as_str) != Some("keep-english") {
                fail(file, format!("{label} category 应为 keep-english"));
            }
            if !is_non_empty_string(item.get("reason")) {
                fail(file, format!("{label} reason 不能为空"));
            }
            if !is_non_empty_string(item.get("location")) {
                fail(file, format!("{label} location 不能为空"));
            }
        }
    }

    let excluded = doc.get("excluded");
    if !excluded.map(Value::is_array).unwrap_or(false) {
        fail(file, "excluded 必须为数组".to_string());
    } else if let Some(items) = excluded.and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("excluded[{index}]");
            if !is_plain_object(item) {
                fail(file, format!("{label} 不是对象"));
                continue;
            }
            let en_value = item.get("en");
            if !is_non_empty_string(en_value) {
                fail(file, format!("{label} en 不能为空"));
            } else if let Some(en) = en_value.and_then(Value::as_str) {
                if !seen.insert(en.to_string()) {
                    fail(file, format!("{label} en 重复"));
                }
                claim("excluded", en, &mut *fail);
                if renderer_set.contains(en) {
                    fail(file, format!("{label} 不应同时出现在 renderer-extra"));
                }
            }
            if !is_non_empty_string(item.get("category")) {
                fail(file, format!("{label} category 不能为空"));
            }
            if !is_non_empty_string(item.get("reason")) {
                fail(file, format!("{label} reason 不能为空"));
            }
            if !is_non_empty_string(item.get("location")) {
                fail(file, format!("{label} location 不能为空"));
            }
        }
    }

    let extra = doc.get("extraRendererEntries");
    if !extra.map(Value::is_array).unwrap_or(false) {
        fail(file, "extraRendererEntries 必须为数组".to_string());
    } else if let Some(items) = extra.and_then(Value::as_array) {
        for (index, item) in items.iter().enumerate() {
            let label = format!("extraRendererEntries[{index}]");
            if !is_non_empty_string(Some(item)) {
                fail(file, format!("{label} 必须为非空字符串"));
            } else if let Some(en) = item.as_str() {
                claim("extraRendererEntries", en, &mut *fail);
                if !renderer_set.contains(en) {
                    fail(
                        file,
                        format!(
                            "{label} 在 renderer-extra.json 中不存在：{}",
                            js_str(Some(item))
                        ),
                    );
                }
            }
        }
    }

    if let Some(items) = doc.get("sameAsEnAllowed").and_then(Value::as_array) {
        let mut seen: HashSet<String> = HashSet::new();
        for (index, item) in items.iter().enumerate() {
            let label = format!("sameAsEnAllowed[{index}]");
            if !is_plain_object(item) {
                fail(file, format!("{label} 不是对象"));
                continue;
            }
            let en_value = item.get("en");
            if !is_non_empty_string(en_value) {
                fail(file, format!("{label} en 不能为空"));
            }
            if !is_non_empty_string(item.get("reason")) {
                fail(file, format!("{label} reason 不能为空"));
            }
            let key = item.get("key").and_then(Value::as_str).unwrap_or_default();
            let en = en_value.and_then(Value::as_str).unwrap_or_default();
            let pair = format!("{key}|{en}");
            if !seen.insert(pair) {
                fail(file, format!("{label} 重复"));
            }
            let exists = if !key.is_empty() {
                main_by_key
                    .get(key)
                    .map(|value| value == en)
                    .unwrap_or(false)
            } else {
                main_entries
                    .iter()
                    .any(|entry| entry.get("en").and_then(Value::as_str) == Some(en))
                    || renderer_set.contains(en)
            };
            if !exists {
                fail(
                    file,
                    format!("{label} 未匹配到词库条目：{}", js_str(Some(item))),
                );
            }
        }
    }

    // 覆盖度自洽：官方覆盖 + 渲染层候选译文（扣除扫描外补充）+ 保留英文 + 排除 = candidateTotal
    if let (Some(official), Some(keep), Some(excl), Some(extra_items), Some(total)) = (
        doc.get("officialCovered").and_then(Value::as_array),
        doc.get("keepEnglish").and_then(Value::as_array),
        doc.get("excluded").and_then(Value::as_array),
        doc.get("extraRendererEntries").and_then(Value::as_array),
        candidate_total,
    ) {
        let extra_count = extra_items.len() as i64;
        let translated_candidates = renderer_entries.len() as i64 - extra_count;
        let sum =
            official.len() as i64 + translated_candidates + keep.len() as i64 + excl.len() as i64;
        if sum != total as i64 {
            fail(
                file,
                format!(
                    "候选覆盖数不自洽：officialCovered({}) + renderer候选译文({}) + keepEnglish({}) + excluded({}) = {}，应等于 candidateTotal({})",
                    official.len(),
                    translated_candidates,
                    keep.len(),
                    excl.len(),
                    sum,
                    total
                ),
            );
        }
    }
    true
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct ValidationSummary {
    pub renderer_entries: usize,
    pub extra_renderer_entries: usize,
    pub main_entries: usize,
    pub terms: usize,
    pub conventions: usize,
    pub official_covered: usize,
    pub keep_english: usize,
    pub excluded: usize,
    pub candidate_total: u64,
}

use serde::Serialize;

pub struct ValidationResult {
    pub errors: Vec<String>,
    pub summary: ValidationSummary,
}

fn load_doc(locale_dir: &Path, file: &str, errors: &mut Vec<String>) -> Option<Value> {
    let full = locale_dir.join(file);
    match fs::read_to_string(&full) {
        Ok(text) => match serde_json::from_str::<Value>(&text) {
            Ok(value) => Some(value),
            Err(err) => {
                errors.push(format!("{file}: 无法读取或解析 JSON：{err}"));
                None
            }
        },
        Err(err) => {
            errors.push(format!("{file}: 无法读取或解析 JSON：{err}"));
            None
        }
    }
}

pub fn validate_locale_dir(locale_dir: &Path) -> ValidationResult {
    let mut errors: Vec<String> = Vec::new();
    let renderer_doc = load_doc(locale_dir, FILE_RENDERER, &mut errors);
    let main_doc = load_doc(locale_dir, FILE_MAIN, &mut errors);
    let glossary_doc = load_doc(locale_dir, FILE_GLOSSARY, &mut errors);
    let whitelist_doc = load_doc(locale_dir, FILE_WHITELIST, &mut errors);

    let mut allowed_same_pairs: HashSet<(String, String)> = HashSet::new();
    if let Some(items) = whitelist_doc
        .as_ref()
        .and_then(|doc| doc.get("sameAsEnAllowed"))
        .and_then(Value::as_array)
    {
        for item in items {
            if is_plain_object(item) {
                let key = item.get("key").and_then(Value::as_str).unwrap_or_default();
                let en = item.get("en").and_then(Value::as_str).unwrap_or_default();
                allowed_same_pairs.insert((key.to_string(), en.to_string()));
            }
        }
    }
    let allow_same = |entry: &Value| -> bool {
        let key = entry.get("key").and_then(Value::as_str).unwrap_or_default();
        let en = entry.get("en").and_then(Value::as_str).unwrap_or_default();
        allowed_same_pairs.contains(&(key.to_string(), en.to_string()))
            || allowed_same_pairs.contains(&(String::new(), en.to_string()))
    };
    let mut fail = |file: &str, message: String| {
        errors.push(format!("{file}: {message}"));
    };

    let renderer_entries = renderer_doc
        .as_ref()
        .map(|doc| {
            check_dictionary(
                FILE_RENDERER,
                doc,
                "renderer-extra",
                true,
                &allow_same,
                &mut fail,
            )
        })
        .unwrap_or_default();
    let main_entries = main_doc
        .as_ref()
        .map(|doc| check_dictionary(FILE_MAIN, doc, "main", true, &allow_same, &mut fail))
        .unwrap_or_default();
    let terms = glossary_doc
        .as_ref()
        .map(|doc| check_glossary(doc, &mut fail))
        .unwrap_or_default();
    let whitelist_checked = whitelist_doc
        .as_ref()
        .map(|doc| {
            check_whitelist(doc, &renderer_entries, &main_entries, &mut fail);
        })
        .is_some();

    let summary = ValidationSummary {
        renderer_entries: renderer_entries.len(),
        extra_renderer_entries: if whitelist_checked {
            whitelist_doc
                .as_ref()
                .and_then(|doc| doc.get("extraRendererEntries"))
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0)
        } else {
            0
        },
        main_entries: main_entries.len(),
        terms: terms.len(),
        conventions: glossary_doc
            .as_ref()
            .and_then(|doc| doc.get("conventions"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        official_covered: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("officialCovered"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        keep_english: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("keepEnglish"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        excluded: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("excluded"))
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0),
        candidate_total: whitelist_doc
            .as_ref()
            .and_then(|doc| doc.get("candidateTotal"))
            .and_then(Value::as_u64)
            .unwrap_or(0),
    };
    ValidationResult { errors, summary }
}
