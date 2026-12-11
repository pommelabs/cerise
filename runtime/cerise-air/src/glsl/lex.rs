//! Splits GLSL source into tokens, keeping line breaks so the
//! preprocessor can find its directives.

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Ident(String),
    Int(i64),
    /// An unsigned literal (`1u`, GLSL ES 3.00).
    UInt(u32),
    Float(f32),
    /// An operator or punctuation, such as `+=` or `{`.
    Punct(&'static str),
    /// `#` at the start of a line.
    Hash,
    Newline,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub tok: Tok,
    pub line: u32,
}

const PUNCTS: &[&str] = &[
    "<<=", ">>=", "++", "--", "<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "^^", "+=", "-=",
    "*=", "/=", "%=", "&=", "|=", "^=", "##", "(", ")", "[", "]", "{", "}", ".", ",", ";", ":",
    "?", "+", "-", "*", "/", "%", "<", ">", "!", "~", "=", "&", "|", "^", "#",
];

/// Removes comments (keeping their line breaks) and joins lines ending
/// in a backslash.
fn strip(src: &str) -> String {
    let src = src.replace("\r\n", "\n").replace('\r', "\n");
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let mut pending_lines = 0;
    while i < b.len() {
        if b[i] == b'\\' && b.get(i + 1) == Some(&b'\n') {
            i += 2;
            pending_lines += 1;
            continue;
        }
        if b[i] == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            out.push(' ');
            while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                if b[i] == b'\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i += 2;
            continue;
        }
        if b[i] == b'\n' {
            for _ in 0..pending_lines {
                out.push('\n');
            }
            pending_lines = 0;
        }
        // Only ASCII matters to GLSL; anything else becomes a space.
        out.push(if b[i].is_ascii() { b[i] as char } else { ' ' });
        i += 1;
    }
    out
}

pub fn lex(src: &str) -> Result<Vec<Token>, String> {
    let s = strip(src);
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut line = 1u32;
    let mut line_start = true;
    while i < b.len() {
        let c = b[i];
        if c == b'\n' {
            out.push(Token {
                tok: Tok::Newline,
                line,
            });
            line += 1;
            i += 1;
            line_start = true;
            continue;
        }
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if c == b'#' && line_start {
            out.push(Token {
                tok: Tok::Hash,
                line,
            });
            i += 1;
            line_start = false;
            continue;
        }
        line_start = false;
        if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Token {
                tok: Tok::Ident(s[start..i].to_string()),
                line,
            });
            continue;
        }
        if c.is_ascii_digit() || (c == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit)) {
            let (tok, len) = number(&s[i..]).map_err(|e| format!("{line}: {e}"))?;
            out.push(Token { tok, line });
            i += len;
            continue;
        }
        let rest = &s[i..];
        let Some(p) = PUNCTS.iter().find(|p| rest.starts_with(**p)) else {
            return Err(format!("{line}: unexpected character '{}'", c as char));
        };
        out.push(Token {
            tok: Tok::Punct(p),
            line,
        });
        i += p.len();
    }
    out.push(Token {
        tok: Tok::Newline,
        line,
    });
    Ok(out)
}

fn number(s: &str) -> Result<(Tok, usize), String> {
    let b = s.as_bytes();
    if b.len() > 1 && b[0] == b'0' && (b[1] == b'x' || b[1] == b'X') {
        let mut i = 2;
        while i < b.len() && b[i].is_ascii_hexdigit() {
            i += 1;
        }
        let v = u64::from_str_radix(&s[2..i], 16).map_err(|e| e.to_string())?;
        return Ok(int_suffix(b, i, v));
    }
    let mut i = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let mut float = false;
    if i < b.len() && b[i] == b'.' {
        float = true;
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            float = true;
            i = j;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    if float {
        let v: f32 = s[..i]
            .parse()
            .map_err(|_| format!("bad number {}", &s[..i]))?;
        if i < b.len() && (b[i] == b'f' || b[i] == b'F') {
            i += 1;
        }
        return Ok((Tok::Float(v), i));
    }
    if i < b.len() && (b[i] == b'f' || b[i] == b'F') {
        let v: f32 = s[..i]
            .parse()
            .map_err(|_| format!("bad number {}", &s[..i]))?;
        return Ok((Tok::Float(v), i + 1));
    }
    let v = if b[0] == b'0' && i > 1 {
        u64::from_str_radix(&s[1..i], 8).map_err(|e| e.to_string())?
    } else {
        s[..i].parse::<u64>().map_err(|e| e.to_string())?
    };
    Ok(int_suffix(b, i, v))
}

fn int_suffix(b: &[u8], i: usize, v: u64) -> (Tok, usize) {
    if i < b.len() && (b[i] == b'u' || b[i] == b'U') {
        (Tok::UInt(v as u32), i + 1)
    } else {
        (Tok::Int(v as u32 as i32 as i64), i)
    }
}
