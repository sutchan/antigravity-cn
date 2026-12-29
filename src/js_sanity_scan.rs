// src/js_sanity_scan.rs v2.0.1
// JS 静态扫描辅助：字符串/正则/模板字面量跳过与标识符判定，供 js_sanity 主循环复用。

#[derive(Clone, Copy)]
pub(crate) enum Prev {
    Start,
    Operand,
    Operator,
}

#[derive(Clone, Copy)]
pub(crate) struct Open {
    pub(crate) kind: char,
    pub(crate) template_expr: bool,
}

pub(crate) fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$' || (!c.is_ascii() && c.is_alphabetic())
}

pub(crate) fn is_ident_part(c: char) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

pub(crate) fn regex_allowed(prev: Prev) -> bool {
    matches!(prev, Prev::Start | Prev::Operator)
}

pub(crate) fn skip_string(chars: &[char], mut i: usize, quote: char) -> Result<usize, String> {
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if c == quote {
            return Ok(i + 1);
        }
        if c == '\n' || c == '\r' {
            return Err("字符串字面量未闭合".to_string());
        }
        i += 1;
    }
    Err("字符串字面量未闭合".to_string())
}

pub(crate) fn skip_regex(chars: &[char], mut i: usize) -> Result<usize, String> {
    let mut in_class = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if c == '\n' || c == '\r' {
            return Err("正则字面量未闭合".to_string());
        }
        if in_class {
            if c == ']' {
                in_class = false;
            }
        } else if c == '[' {
            in_class = true;
        } else if c == '/' {
            i += 1;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            return Ok(i);
        }
        i += 1;
    }
    Err("正则字面量未闭合".to_string())
}

pub(crate) fn skip_template_text(
    chars: &[char],
    mut i: usize,
    stack: &mut Vec<Open>,
) -> Result<(usize, Option<usize>), String> {
    // 返回 (新下标, 若遇到 ${ 则返回进入表达式的下标)
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if c == '`' {
            stack.pop();
            return Ok((i + 1, None));
        }
        if c == '$' && i + 1 < chars.len() && chars[i + 1] == '{' {
            stack.push(Open {
                kind: '{',
                template_expr: true,
            });
            return Ok((i + 2, Some(i + 2)));
        }
        i += 1;
    }
    Err("模板字符串未闭合".to_string())
}
