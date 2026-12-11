//! The GLSL ES preprocessor: `#define` (with arguments), `#undef`,
//! conditionals, `#version`, `#extension`, `#pragma`, `#line` and
//! `#error`.

use std::collections::{HashMap, HashSet};

use super::lex::{Tok, Token};

#[derive(Clone)]
struct Macro {
    params: Option<Vec<String>>,
    body: Vec<Tok>,
}

pub struct Output {
    pub tokens: Vec<Token>,
    /// What `#version` said: 100 when it is missing.
    pub version: u32,
}

/// Runs the preprocessor over `tokens`, with `defines` predefined.
pub fn preprocess(tokens: Vec<Token>, defines: &[(&str, &str)]) -> Result<Output, String> {
    let mut macros: HashMap<String, Macro> = HashMap::new();
    for (k, v) in defines {
        let body = super::lex::lex(v)?
            .into_iter()
            .map(|t| t.tok)
            .filter(|t| *t != Tok::Newline)
            .collect();
        macros.insert(k.to_string(), Macro { params: None, body });
    }
    // Lines of tokens.
    let mut lines: Vec<Vec<Token>> = vec![Vec::new()];
    for t in tokens {
        if t.tok == Tok::Newline {
            lines.push(Vec::new());
        } else {
            lines.last_mut().unwrap().push(t);
        }
    }
    let mut out = Vec::new();
    let mut version = 100;
    // Each open conditional: (this branch is on, some branch was taken,
    // the enclosing one is on).
    let mut stack: Vec<(bool, bool, bool)> = Vec::new();
    let active = |stack: &[(bool, bool, bool)]| stack.last().is_none_or(|s| s.0 && s.2);
    let mut pending: Vec<Token> = Vec::new();
    for line in lines {
        if line.first().map(|t| &t.tok) == Some(&Tok::Hash) {
            let ln = line[0].line;
            let name = match line.get(1).map(|t| &t.tok) {
                Some(Tok::Ident(n)) => n.clone(),
                None => continue,
                _ => return Err(format!("{ln}: bad directive")),
            };
            let rest = &line[2..];
            let on = active(&stack);
            match name.as_str() {
                "if" | "ifdef" | "ifndef" => {
                    let cond = if !on {
                        false
                    } else if name == "if" {
                        eval(rest, &macros).map_err(|e| format!("{ln}: {e}"))? != 0
                    } else {
                        let Some(Tok::Ident(m)) = rest.first().map(|t| &t.tok) else {
                            return Err(format!("{ln}: #{name} needs a name"));
                        };
                        macros.contains_key(m) == (name == "ifdef")
                    };
                    stack.push((cond, cond, on));
                }
                "elif" => {
                    let Some(top) = stack.last().copied() else {
                        return Err(format!("{ln}: #elif without #if"));
                    };
                    let cond = !top.1
                        && top.2
                        && eval(rest, &macros).map_err(|e| format!("{ln}: {e}"))? != 0;
                    *stack.last_mut().unwrap() = (cond, top.1 || cond, top.2);
                }
                "else" => {
                    let Some(top) = stack.last().copied() else {
                        return Err(format!("{ln}: #else without #if"));
                    };
                    *stack.last_mut().unwrap() = (!top.1, true, top.2);
                }
                "endif" => {
                    if stack.pop().is_none() {
                        return Err(format!("{ln}: #endif without #if"));
                    }
                }
                _ if !on => {}
                "define" => {
                    let Some(Tok::Ident(m)) = rest.first().map(|t| &t.tok) else {
                        return Err(format!("{ln}: #define needs a name"));
                    };
                    // A parameter list starts right after the name, with no
                    // space; the lexer drops spaces, so take any `(`.
                    let (params, body) = if rest.get(1).map(|t| &t.tok) == Some(&Tok::Punct("(")) {
                        let mut params = Vec::new();
                        let mut i = 2;
                        loop {
                            match rest.get(i).map(|t| &t.tok) {
                                Some(Tok::Ident(p)) => params.push(p.clone()),
                                Some(Tok::Punct(")")) => {
                                    i += 1;
                                    break;
                                }
                                Some(Tok::Punct(",")) => {}
                                _ => return Err(format!("{ln}: bad macro parameters")),
                            }
                            i += 1;
                        }
                        (Some(params), &rest[i..])
                    } else {
                        (None, &rest[1..])
                    };
                    macros.insert(
                        m.clone(),
                        Macro {
                            params,
                            body: body.iter().map(|t| t.tok.clone()).collect(),
                        },
                    );
                }
                "undef" => {
                    if let Some(Tok::Ident(m)) = rest.first().map(|t| &t.tok) {
                        macros.remove(m);
                    }
                }
                "version" => {
                    if let Some(Tok::Int(v)) = rest.first().map(|t| &t.tok) {
                        version = *v as u32;
                    }
                }
                "error" => return Err(format!("{ln}: #error")),
                // Extensions are all on; pragmas and line numbers don't
                // change the code.
                _ => {}
            }
            continue;
        }
        if active(&stack) {
            pending.extend(line);
        }
    }
    if !stack.is_empty() {
        return Err("missing #endif".into());
    }
    let mut expanding = HashSet::new();
    expand(&pending, &macros, &mut expanding, &mut out)?;
    Ok(Output {
        tokens: out,
        version,
    })
}

/// Expands macros in `input` into `out`.
fn expand(
    input: &[Token],
    macros: &HashMap<String, Macro>,
    expanding: &mut HashSet<String>,
    out: &mut Vec<Token>,
) -> Result<(), String> {
    let mut i = 0;
    while i < input.len() {
        let t = &input[i];
        let Tok::Ident(name) = &t.tok else {
            out.push(t.clone());
            i += 1;
            continue;
        };
        let line = t.line;
        if name == "__LINE__" {
            out.push(Token {
                tok: Tok::Int(line as i64),
                line,
            });
            i += 1;
            continue;
        }
        let Some(m) = macros.get(name).filter(|_| !expanding.contains(name)) else {
            out.push(t.clone());
            i += 1;
            continue;
        };
        let mut body: Vec<Token> = Vec::new();
        match &m.params {
            None => {
                body = m
                    .body
                    .iter()
                    .map(|tok| Token {
                        tok: tok.clone(),
                        line,
                    })
                    .collect();
                i += 1;
            }
            Some(params) => {
                if input.get(i + 1).map(|t| &t.tok) != Some(&Tok::Punct("(")) {
                    out.push(t.clone());
                    i += 1;
                    continue;
                }
                // Gather the arguments.
                let mut args: Vec<Vec<Token>> = vec![Vec::new()];
                let mut depth = 0;
                let mut j = i + 2;
                loop {
                    let Some(a) = input.get(j) else {
                        return Err(format!("{line}: unterminated macro call {name}"));
                    };
                    match &a.tok {
                        Tok::Punct("(") => depth += 1,
                        Tok::Punct(")") if depth == 0 => break,
                        Tok::Punct(")") => depth -= 1,
                        Tok::Punct(",") if depth == 0 => {
                            args.push(Vec::new());
                            j += 1;
                            continue;
                        }
                        _ => {}
                    }
                    args.last_mut().unwrap().push(a.clone());
                    j += 1;
                }
                if params.is_empty() && args.len() == 1 && args[0].is_empty() {
                    args.clear();
                }
                // Arguments are expanded before substitution.
                let mut expanded = Vec::new();
                for a in &args {
                    let mut e = Vec::new();
                    expand(a, macros, expanding, &mut e)?;
                    expanded.push(e);
                }
                let mut k = 0;
                while k < m.body.len() {
                    let tok = &m.body[k];
                    // Token pasting.
                    if m.body.get(k + 1) == Some(&Tok::Punct("##")) {
                        let lhs = subst_text(tok, params, &args);
                        let rhs = m
                            .body
                            .get(k + 2)
                            .map(|r| subst_text(r, params, &args))
                            .unwrap_or_default();
                        let joined = super::lex::lex(&format!("{lhs}{rhs}"))?;
                        body.extend(joined.into_iter().filter(|t| t.tok != Tok::Newline).map(
                            |mut t| {
                                t.line = line;
                                t
                            },
                        ));
                        k += 3;
                        continue;
                    }
                    if let Tok::Ident(p) = tok {
                        if let Some(n) = params.iter().position(|x| x == p) {
                            body.extend(expanded.get(n).cloned().unwrap_or_default());
                            k += 1;
                            continue;
                        }
                    }
                    body.push(Token {
                        tok: tok.clone(),
                        line,
                    });
                    k += 1;
                }
                i = j + 1;
            }
        }
        expanding.insert(name.clone());
        // The rest of the input may hold a function-like macro's
        // arguments, so rescan the body together with it.
        let mut again = Vec::new();
        expand(&body, macros, expanding, &mut again)?;
        expanding.remove(name);
        out.extend(again);
    }
    Ok(())
}

fn subst_text(tok: &Tok, params: &[String], args: &[Vec<Token>]) -> String {
    if let Tok::Ident(p) = tok {
        if let Some(n) = params.iter().position(|x| x == p) {
            return args
                .get(n)
                .map(|a| a.iter().map(|t| tok_text(&t.tok)).collect::<String>())
                .unwrap_or_default();
        }
    }
    tok_text(tok)
}

fn tok_text(t: &Tok) -> String {
    match t {
        Tok::Ident(s) => s.clone(),
        Tok::Int(i) => i.to_string(),
        Tok::UInt(i) => format!("{i}u"),
        Tok::Float(f) => format!("{f:?}"),
        Tok::Punct(p) => p.to_string(),
        Tok::Hash => "#".into(),
        Tok::Newline => "\n".into(),
    }
}

/// Evaluates a `#if` expression.
fn eval(tokens: &[Token], macros: &HashMap<String, Macro>) -> Result<i64, String> {
    // Replace defined(X) first, then expand the rest.
    let mut pre = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].tok == Tok::Ident("defined".into()) {
            let (name, skip) = match (tokens.get(i + 1).map(|t| &t.tok), tokens.get(i + 2)) {
                (
                    Some(Tok::Punct("(")),
                    Some(Token {
                        tok: Tok::Ident(n), ..
                    }),
                ) => (n.clone(), 4),
                (Some(Tok::Ident(n)), _) => (n.clone(), 2),
                _ => return Err("bad defined()".into()),
            };
            pre.push(Token {
                tok: Tok::Int(macros.contains_key(&name) as i64),
                line: tokens[i].line,
            });
            i += skip;
            continue;
        }
        pre.push(tokens[i].clone());
        i += 1;
    }
    let mut toks = Vec::new();
    expand(&pre, macros, &mut HashSet::new(), &mut toks)?;
    let toks: Vec<Tok> = toks.into_iter().map(|t| t.tok).collect();
    let mut p = 0;
    let v = cond_expr(&toks, &mut p)?;
    Ok(v)
}

fn prec(op: &str) -> Option<u8> {
    Some(match op {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | ">" | "<=" | ">=" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => return None,
    })
}

fn cond_expr(t: &[Tok], p: &mut usize) -> Result<i64, String> {
    let c = binary(t, p, 1)?;
    if t.get(*p) == Some(&Tok::Punct("?")) {
        *p += 1;
        let a = cond_expr(t, p)?;
        if t.get(*p) != Some(&Tok::Punct(":")) {
            return Err("missing : in #if".into());
        }
        *p += 1;
        let b = cond_expr(t, p)?;
        return Ok(if c != 0 { a } else { b });
    }
    Ok(c)
}

fn binary(t: &[Tok], p: &mut usize, min: u8) -> Result<i64, String> {
    let mut lhs = unary(t, p)?;
    while let Some(Tok::Punct(op)) = t.get(*p) {
        let Some(pr) = prec(op).filter(|&pr| pr >= min) else {
            break;
        };
        *p += 1;
        let rhs = binary(t, p, pr + 1)?;
        lhs = match *op {
            "||" => ((lhs != 0) || (rhs != 0)) as i64,
            "&&" => ((lhs != 0) && (rhs != 0)) as i64,
            "|" => lhs | rhs,
            "^" => lhs ^ rhs,
            "&" => lhs & rhs,
            "==" => (lhs == rhs) as i64,
            "!=" => (lhs != rhs) as i64,
            "<" => (lhs < rhs) as i64,
            ">" => (lhs > rhs) as i64,
            "<=" => (lhs <= rhs) as i64,
            ">=" => (lhs >= rhs) as i64,
            "<<" => lhs.wrapping_shl(rhs as u32),
            ">>" => lhs.wrapping_shr(rhs as u32),
            "+" => lhs.wrapping_add(rhs),
            "-" => lhs.wrapping_sub(rhs),
            "*" => lhs.wrapping_mul(rhs),
            "/" if rhs != 0 => lhs / rhs,
            "%" if rhs != 0 => lhs % rhs,
            _ => return Err("division by zero in #if".into()),
        };
    }
    Ok(lhs)
}

fn unary(t: &[Tok], p: &mut usize) -> Result<i64, String> {
    let tok = t.get(*p).cloned().ok_or("#if expression ends early")?;
    *p += 1;
    Ok(match tok {
        Tok::Int(i) => i,
        Tok::UInt(i) => i as i64,
        // Names left after expansion are 0.
        Tok::Ident(_) => 0,
        Tok::Punct("(") => {
            let v = cond_expr(t, p)?;
            if t.get(*p) != Some(&Tok::Punct(")")) {
                return Err("missing ) in #if".into());
            }
            *p += 1;
            v
        }
        Tok::Punct("-") => -unary(t, p)?,
        Tok::Punct("+") => unary(t, p)?,
        Tok::Punct("!") => (unary(t, p)? == 0) as i64,
        Tok::Punct("~") => !unary(t, p)?,
        other => return Err(format!("unexpected {other:?} in #if")),
    })
}
