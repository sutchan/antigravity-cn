// src/js_sanity.rs v2.0.0
// 轻量 JS 结构完整性检查（替代运行 Node vm 的语法校验）：确认字符串/模板/注释/正则闭合且括号配对。
// 仅用于构建门禁的静态健康检查，不执行任何代码。

#[derive(Clone, Copy)]
enum Prev {
    Start,
    Operand,
    Operator,
}

#[derive(Clone, Copy)]
struct Open {
    kind: char,
    template_expr: bool,
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$' || (!c.is_ascii() && c.is_alphabetic())
}

fn is_ident_part(c: char) -> bool {
    is_ident_start(c) || c.is_ascii_digit()
}

fn regex_allowed(prev: Prev) -> bool {
    matches!(prev, Prev::Start | Prev::Operator)
}

fn skip_string(chars: &[char], mut i: usize, quote: char) -> Result<usize, String> {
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

fn skip_regex(chars: &[char], mut i: usize) -> Result<usize, String> {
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

fn skip_template_text(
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

pub fn check_js_balance(source: &str) -> Result<(), String> {
    let chars: Vec<char> = source.chars().collect();
    let mut stack: Vec<Open> = Vec::new();
    let mut prev = Prev::Start;
    let mut i = 0usize;
    let mut template_mode = false;

    while i < chars.len() {
        if template_mode {
            let (next, _) = skip_template_text(&chars, i, &mut stack)?;
            i = next;
            template_mode = false;
            prev = Prev::Operand;
            continue;
        }
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            loop {
                if i + 1 >= chars.len() {
                    return Err("块注释未闭合".to_string());
                }
                if chars[i] == '*' && chars[i + 1] == '/' {
                    i += 2;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if c == '\'' || c == '"' {
            i = skip_string(&chars, i + 1, c)?;
            prev = Prev::Operand;
            continue;
        }
        if c == '`' {
            stack.push(Open {
                kind: '`',
                template_expr: false,
            });
            template_mode = true;
            i += 1;
            continue;
        }
        if c == '/' && regex_allowed(prev) {
            i = skip_regex(&chars, i + 1)?;
            prev = Prev::Operand;
            continue;
        }
        if c == '(' || c == '[' || c == '{' {
            stack.push(Open {
                kind: c,
                template_expr: false,
            });
            prev = Prev::Start;
            i += 1;
            continue;
        }
        if c == ')' || c == ']' || c == '}' {
            let Some(open) = stack.pop() else {
                return Err(format!("多余的闭合括号：{c}"));
            };
            let expected = match c {
                ')' => '(',
                ']' => '[',
                _ => '{',
            };
            if open.kind != expected {
                return Err(format!("括号不匹配：期望闭合 {} 实际 {c}", open.kind));
            }
            i += 1;
            if c == '}' && open.template_expr {
                template_mode = true;
                continue;
            }
            prev = Prev::Operand;
            continue;
        }
        if is_ident_start(c) {
            let start = i;
            while i < chars.len() && is_ident_part(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            prev = match word.as_str() {
                "return" | "typeof" | "case" | "delete" | "void" | "throw" | "new" | "in"
                | "of" | "do" | "else" | "yield" | "await" | "instanceof" => Prev::Operator,
                _ => Prev::Operand,
            };
            continue;
        }
        if c.is_ascii_digit() {
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '.' || chars[i] == '_')
            {
                i += 1;
            }
            prev = Prev::Operand;
            continue;
        }
        // 其余符号视为运算符/标点
        prev = Prev::Operator;
        i += 1;
    }
    if template_mode {
        return Err("模板字符串未闭合".to_string());
    }
    if let Some(open) = stack.pop() {
        return Err(format!("括号未闭合：{}", open.kind));
    }
    if stack.is_empty() && source.trim().is_empty() {
        return Err("脚本内容为空".to_string());
    }
    Ok(())
}
