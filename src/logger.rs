// src/logger.rs v2.0.0
// 操作日志：写入工具数据目录的 logs/patch.log，仅记录动作/状态/哈希/版本。
// 脱敏：去除控制字符，屏蔽常见凭据模式，替换用户目录/用户名为占位符，不记录账号与凭据原文。

use crate::time::iso8601_now;
use regex::{Regex, RegexBuilder};
use serde_json::{Map, Value};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;

pub type LogSink = Box<dyn Fn(&str) + Send + Sync>;

pub struct Logger {
    log_file: Option<PathBuf>,
    sink: Option<LogSink>,
}

impl Logger {
    pub fn null() -> Self {
        Self {
            log_file: None,
            sink: None,
        }
    }

    pub fn new(log_file: PathBuf) -> Self {
        Self {
            log_file: Some(log_file),
            sink: None,
        }
    }

    pub fn with_sink(sink: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Self {
            log_file: None,
            sink: Some(Box::new(sink)),
        }
    }

    pub fn info(&self, action: &str, message: &str, meta: Option<&Value>) {
        self.write("INFO", action, message, meta);
    }

    pub fn warn(&self, action: &str, message: &str, meta: Option<&Value>) {
        self.write("WARN", action, message, meta);
    }

    pub fn error(&self, action: &str, message: &str, meta: Option<&Value>) {
        self.write("ERROR", action, message, meta);
    }

    fn write(&self, level: &str, action: &str, message: &str, meta: Option<&Value>) {
        let safe_meta = meta.and_then(sanitize_meta);
        let meta_suffix = safe_meta
            .as_ref()
            .map(|map| format!(" {}", Value::Object(map.clone())))
            .unwrap_or_default();
        let line = format!(
            "[{}] [{}] {}: {}{}",
            iso8601_now(),
            level,
            sanitize_text(action, 60),
            sanitize_text(message, 400),
            meta_suffix
        );
        if let Some(sink) = &self.sink {
            sink(&line);
        }
        if let Some(path) = &self.log_file {
            if let Some(dir) = path.parent() {
                let _ = fs::create_dir_all(dir);
            }
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
                let _ = writeln!(file, "{line}");
            }
        }
    }
}

fn escape_regex(text: &str) -> String {
    regex::escape(text)
}

fn redact_secrets(text: &str) -> String {
    static BEARER: OnceLock<Regex> = OnceLock::new();
    static KEYVAL: OnceLock<Regex> = OnceLock::new();
    static URLPARAM: OnceLock<Regex> = OnceLock::new();
    let bearer = BEARER.get_or_init(|| {
        Regex::new(r"(?i)\b(Bearer|Basic)\s+[A-Za-z0-9._~+/=-]+").expect("bearer 正则合法")
    });
    let keyval = KEYVAL.get_or_init(|| {
        Regex::new(r"(?i)\b(token|password|passwd|secret|api[_-]?key|authorization|cookie)\s*([=:])\s*([^\s,;&]+)")
            .expect("键值正则合法")
    });
    let urlparam = URLPARAM.get_or_init(|| {
        Regex::new(r"(?i)([?&](?:token|key|secret|password|sig)=)[^&\s]+")
            .expect("URL 参数正则合法")
    });
    let out = bearer.replace_all(text, |caps: &regex::Captures| {
        format!("{} [redacted]", &caps[1])
    });
    let out = keyval.replace_all(&out, |caps: &regex::Captures| {
        let value = &caps[3];
        if value.eq_ignore_ascii_case("bearer") || value.eq_ignore_ascii_case("basic") {
            caps[0].to_string()
        } else {
            format!("{}{}[redacted]", &caps[1], &caps[2])
        }
    });
    urlparam
        .replace_all(&out, |caps: &regex::Captures| {
            format!("{}[redacted]", &caps[1])
        })
        .into_owned()
}

pub fn redact_paths(text: &str) -> String {
    static WIN_USERS: OnceLock<Regex> = OnceLock::new();
    static POSIX_USERS: OnceLock<Regex> = OnceLock::new();
    let mut out = text.to_string();
    let home = env::var("USERPROFILE")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| env::var("HOME").ok().filter(|v| !v.is_empty()));
    if let Some(home) = home {
        let mut variants = vec![home.clone()];
        let slash = home.replace('\\', "/");
        if slash != home {
            variants.push(slash);
        }
        for variant in variants {
            if let Ok(re) = RegexBuilder::new(&escape_regex(&variant))
                .case_insensitive(true)
                .build()
            {
                out = re.replace_all(&out, "%USERPROFILE%").into_owned();
            }
        }
    }
    let win_users = WIN_USERS.get_or_init(|| {
        Regex::new(r#"(?i)([A-Za-z]:[\\/]Users[\\/])[^\\/\s"'<>|]+"#).expect("路径正则合法")
    });
    out = win_users.replace_all(&out, "${1}%USER%").into_owned();
    let posix_users = POSIX_USERS.get_or_init(|| {
        Regex::new(r#"([\\/](?:home|Users)[\\/])[^\\/\s"'<>|]+"#).expect("路径正则合法")
    });
    posix_users.replace_all(&out, "${1}%USER%").into_owned()
}

fn sanitize_text(value: &str, max_len: usize) -> String {
    static CONTROL: OnceLock<Regex> = OnceLock::new();
    let control = CONTROL
        .get_or_init(|| Regex::new(r"[\u{0000}-\u{001f}\u{007f}]").expect("控制字符正则合法"));
    let cleaned = control.replace_all(value, " ");
    let trimmed = cleaned.trim();
    let redacted = redact_paths(&redact_secrets(trimmed));
    if redacted.chars().count() > max_len {
        let mut out: String = redacted.chars().take(max_len).collect();
        out.push('…');
        out
    } else {
        redacted
    }
}

fn value_to_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn sanitize_meta(meta: &Value) -> Option<Map<String, Value>> {
    let obj = meta.as_object()?;
    let mut out = Map::new();
    for (key, value) in obj {
        match value {
            Value::String(text) => {
                out.insert(key.clone(), Value::String(sanitize_text(text, 400)));
            }
            Value::Number(_) | Value::Bool(_) => {
                out.insert(key.clone(), value.clone());
            }
            Value::Array(items) => {
                let mapped = items
                    .iter()
                    .map(|item| Value::String(sanitize_text(&value_to_text(item), 400)))
                    .collect();
                out.insert(key.clone(), Value::Array(mapped));
            }
            _ => {}
        }
    }
    Some(out)
}
