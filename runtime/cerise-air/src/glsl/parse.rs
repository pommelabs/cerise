//! Parses preprocessed GLSL ES tokens into a syntax tree.

use std::collections::HashSet;

use super::lex::{Tok, Token};

#[derive(Clone, Debug, PartialEq)]
pub enum TypeSpec {
    /// A built-in type or a struct's name.
    Named(String),
    Struct(StructDef),
}

#[derive(Clone, Debug, PartialEq)]
pub struct StructDef {
    pub name: Option<String>,
    /// Type, name, array size.
    pub fields: Vec<(TypeSpec, String, Option<Expr>)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Storage {
    None,
    Const,
    Attribute,
    Uniform,
    Varying,
    In,
    Out,
    InOut,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Declarator {
    pub name: String,
    /// `Some(None)` for an unsized array (`float a[] = ...`).
    pub array: Option<Option<Expr>>,
    pub init: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Decl {
    pub storage: Storage,
    pub flat: bool,
    pub location: Option<i64>,
    pub ty: TypeSpec,
    /// An array size written after the type (`float[3] a`).
    pub ty_array: Option<Expr>,
    pub vars: Vec<Declarator>,
    pub line: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub storage: Storage,
    pub ty: TypeSpec,
    pub name: Option<String>,
    pub array: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub ret: TypeSpec,
    pub name: String,
    pub params: Vec<Param>,
    pub body: Option<Vec<Stmt>>,
    pub line: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum External {
    Decl(Decl),
    Function(Function),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Decl(Decl),
    Expr(Expr, u32),
    Block(Vec<Stmt>),
    If(Expr, Box<Stmt>, Option<Box<Stmt>>),
    For(Option<Box<Stmt>>, Option<Expr>, Option<Expr>, Box<Stmt>),
    While(Expr, Box<Stmt>),
    DoWhile(Box<Stmt>, Expr),
    Switch(Expr, Vec<Stmt>),
    Case(Expr),
    Default,
    Return(Option<Expr>, u32),
    Break,
    Continue,
    Discard,
    Empty,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Int(i64),
    UInt(u32),
    Float(f32),
    Bool(bool),
    Ident(String),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Unary(&'static str, Box<Expr>),
    /// `=`, `+=` and the rest.
    Assign(&'static str, Box<Expr>, Box<Expr>),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>),
    /// A function call or constructor; `array` is set for array
    /// constructors (`float[3](...)`).
    Call {
        name: String,
        array: Option<Option<Box<Expr>>>,
        args: Vec<Expr>,
    },
    Field(Box<Expr>, String),
    Index(Box<Expr>, Box<Expr>),
    PreInc(Box<Expr>, bool),
    PostInc(Box<Expr>, bool),
    Comma(Box<Expr>, Box<Expr>),
}

pub const BUILTIN_TYPES: &[&str] = &[
    "void",
    "bool",
    "int",
    "uint",
    "float",
    "vec2",
    "vec3",
    "vec4",
    "bvec2",
    "bvec3",
    "bvec4",
    "ivec2",
    "ivec3",
    "ivec4",
    "uvec2",
    "uvec3",
    "uvec4",
    "mat2",
    "mat3",
    "mat4",
    "mat2x2",
    "mat2x3",
    "mat2x4",
    "mat3x2",
    "mat3x3",
    "mat3x4",
    "mat4x2",
    "mat4x3",
    "mat4x4",
    "sampler2D",
    "samplerCube",
    "sampler3D",
    "sampler2DShadow",
    "samplerExternalOES",
    "sampler2DArray",
    "isampler2D",
    "usampler2D",
];

struct P<'a> {
    t: &'a [Token],
    i: usize,
    structs: HashSet<String>,
}

pub fn parse(tokens: &[Token]) -> Result<Vec<External>, String> {
    let mut p = P {
        t: tokens,
        i: 0,
        structs: HashSet::new(),
    };
    let mut out = Vec::new();
    while p.i < p.t.len() {
        if p.eat(";") {
            continue;
        }
        if let Some(e) = p.external()? {
            out.push(e);
        }
    }
    Ok(out)
}

impl P<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i).map(|t| &t.tok)
    }

    fn peek_at(&self, k: usize) -> Option<&Tok> {
        self.t.get(self.i + k).map(|t| &t.tok)
    }

    fn line(&self) -> u32 {
        self.t
            .get(self.i)
            .or(self.t.last())
            .map(|t| t.line)
            .unwrap_or(0)
    }

    fn err<T>(&self, what: &str) -> Result<T, String> {
        let near = match self.peek() {
            Some(Tok::Ident(s)) => format!("'{s}'"),
            Some(Tok::Punct(p)) => format!("'{p}'"),
            Some(t) => format!("{t:?}"),
            None => "end of input".into(),
        };
        Err(format!("{}: {what} near {near}", self.line()))
    }

    fn is(&self, p: &str) -> bool {
        matches!(self.peek(), Some(Tok::Punct(q)) if *q == p)
    }

    fn is_word(&self, w: &str) -> bool {
        matches!(self.peek(), Some(Tok::Ident(s)) if s == w)
    }

    fn eat(&mut self, p: &str) -> bool {
        if self.is(p) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn eat_word(&mut self, w: &str) -> bool {
        if self.is_word(w) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, p: &str) -> Result<(), String> {
        if self.eat(p) {
            Ok(())
        } else {
            self.err(&format!("expected '{p}'"))
        }
    }

    fn ident(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(Tok::Ident(s)) => {
                let s = s.clone();
                self.i += 1;
                Ok(s)
            }
            _ => self.err("expected a name"),
        }
    }

    fn is_type_name(&self, s: &str) -> bool {
        BUILTIN_TYPES.contains(&s) || self.structs.contains(s)
    }

    fn is_qualifier(s: &str) -> bool {
        matches!(
            s,
            "const"
                | "attribute"
                | "uniform"
                | "varying"
                | "in"
                | "out"
                | "inout"
                | "invariant"
                | "centroid"
                | "flat"
                | "smooth"
                | "highp"
                | "mediump"
                | "lowp"
                | "layout"
                | "precise"
        )
    }

    /// Whether a declaration starts here.
    fn starts_decl(&self) -> bool {
        match self.peek() {
            Some(Tok::Ident(s)) if Self::is_qualifier(s) || s == "struct" => true,
            Some(Tok::Ident(s)) if self.is_type_name(s) => {
                // `vec4(...)` and `float[2](...)` are expressions.
                !matches!(self.peek_at(1), Some(Tok::Punct("(")))
                    && !(matches!(self.peek_at(1), Some(Tok::Punct("[")))
                        && self.array_then_paren())
            }
            _ => false,
        }
    }

    fn array_then_paren(&self) -> bool {
        let mut k = 1;
        let mut depth = 0;
        while let Some(t) = self.peek_at(k) {
            match t {
                Tok::Punct("[") => depth += 1,
                Tok::Punct("]") => {
                    depth -= 1;
                    if depth == 0 {
                        return matches!(self.peek_at(k + 1), Some(Tok::Punct("(")));
                    }
                }
                _ => {}
            }
            k += 1;
        }
        false
    }

    /// Qualifiers: storage, `flat`, and a `layout(location = n)`.
    fn qualifiers(&mut self) -> Result<(Storage, bool, Option<i64>), String> {
        let mut storage = Storage::None;
        let mut flat = false;
        let mut location = None;
        loop {
            let Some(Tok::Ident(s)) = self.peek() else {
                break;
            };
            let s = s.clone();
            if !Self::is_qualifier(&s) {
                break;
            }
            self.i += 1;
            match s.as_str() {
                "const" => storage = Storage::Const,
                "attribute" => storage = Storage::Attribute,
                "uniform" => storage = Storage::Uniform,
                "varying" => storage = Storage::Varying,
                "in" => storage = Storage::In,
                "out" => storage = Storage::Out,
                "inout" => storage = Storage::InOut,
                "flat" => flat = true,
                "layout" => {
                    self.expect("(")?;
                    while !self.eat(")") {
                        let key = self.ident()?;
                        let mut value = None;
                        if self.eat("=") {
                            if let Some(Tok::Int(v)) = self.peek() {
                                value = Some(*v);
                                self.i += 1;
                            } else {
                                return self.err("expected a number");
                            }
                        }
                        if key == "location" {
                            location = value;
                        }
                        self.eat(",");
                    }
                }
                _ => {}
            }
        }
        Ok((storage, flat, location))
    }

    fn type_spec(&mut self) -> Result<TypeSpec, String> {
        if self.eat_word("struct") {
            let name = match self.peek() {
                Some(Tok::Ident(_)) => Some(self.ident()?),
                _ => None,
            };
            self.expect("{")?;
            let mut fields = Vec::new();
            while !self.eat("}") {
                let _ = self.qualifiers()?;
                let ty = self.type_spec()?;
                loop {
                    let n = self.ident()?;
                    let arr = if self.eat("[") {
                        let e = self.expr()?;
                        self.expect("]")?;
                        Some(e)
                    } else {
                        None
                    };
                    fields.push((ty.clone(), n, arr));
                    if !self.eat(",") {
                        break;
                    }
                }
                self.expect(";")?;
            }
            if let Some(n) = &name {
                self.structs.insert(n.clone());
            }
            return Ok(TypeSpec::Struct(StructDef { name, fields }));
        }
        let n = self.ident()?;
        if !self.is_type_name(&n) {
            self.i -= 1;
            return self.err("expected a type");
        }
        Ok(TypeSpec::Named(n))
    }

    fn external(&mut self) -> Result<Option<External>, String> {
        let line = self.line();
        // precision highp float;
        if self.eat_word("precision") {
            while !self.eat(";") {
                if self.peek().is_none() {
                    return self.err("expected ';'");
                }
                self.i += 1;
            }
            return Ok(None);
        }
        // invariant gl_Position;
        if self.is_word("invariant") && matches!(self.peek_at(1), Some(Tok::Ident(s)) if !Self::is_qualifier(s) && !self.is_type_name(s))
        {
            while !self.eat(";") {
                self.i += 1;
            }
            return Ok(None);
        }
        let (storage, flat, location) = self.qualifiers()?;
        // A bare `layout(...) in;` or `precision` handled above.
        if self.eat(";") {
            return Ok(None);
        }
        let ty = self.type_spec()?;
        if self.eat(";") {
            // A struct declaration alone.
            return Ok(Some(External::Decl(Decl {
                storage,
                flat,
                location,
                ty,
                ty_array: None,
                vars: Vec::new(),
                line,
            })));
        }
        let ty_array = if self.eat("[") {
            let e = self.expr()?;
            self.expect("]")?;
            Some(e)
        } else {
            None
        };
        let name = self.ident()?;
        if self.eat("(") {
            let mut params = Vec::new();
            if !self.eat(")") {
                loop {
                    if self.is_word("void") && matches!(self.peek_at(1), Some(Tok::Punct(")"))) {
                        self.i += 1;
                        self.expect(")")?;
                        break;
                    }
                    let (pstorage, _, _) = self.qualifiers()?;
                    let pty = self.type_spec()?;
                    let mut array = None;
                    if self.eat("[") {
                        array = Some(self.expr()?);
                        self.expect("]")?;
                    }
                    let pname = match self.peek() {
                        Some(Tok::Ident(_)) => Some(self.ident()?),
                        _ => None,
                    };
                    if self.eat("[") {
                        array = Some(self.expr()?);
                        self.expect("]")?;
                    }
                    params.push(Param {
                        storage: if pstorage == Storage::None || pstorage == Storage::Const {
                            Storage::In
                        } else {
                            pstorage
                        },
                        ty: pty,
                        name: pname,
                        array,
                    });
                    if self.eat(")") {
                        break;
                    }
                    self.expect(",")?;
                }
            }
            let body = if self.eat(";") {
                None
            } else {
                Some(self.block()?)
            };
            return Ok(Some(External::Function(Function {
                ret: ty,
                name,
                params,
                body,
                line,
            })));
        }
        let decl = self.rest_of_decl(storage, flat, location, ty, ty_array, name, line)?;
        Ok(Some(External::Decl(decl)))
    }

    #[allow(clippy::too_many_arguments)]
    fn rest_of_decl(
        &mut self,
        storage: Storage,
        flat: bool,
        location: Option<i64>,
        ty: TypeSpec,
        ty_array: Option<Expr>,
        first: String,
        line: u32,
    ) -> Result<Decl, String> {
        let mut vars = Vec::new();
        let mut name = first;
        loop {
            let array = if self.eat("[") {
                if self.eat("]") {
                    Some(None)
                } else {
                    let e = self.expr()?;
                    self.expect("]")?;
                    Some(Some(e))
                }
            } else {
                None
            };
            let init = if self.eat("=") {
                Some(self.assignment()?)
            } else {
                None
            };
            vars.push(Declarator { name, array, init });
            if !self.eat(",") {
                break;
            }
            name = self.ident()?;
        }
        self.expect(";")?;
        Ok(Decl {
            storage,
            flat,
            location,
            ty,
            ty_array,
            vars,
            line,
        })
    }

    fn block(&mut self) -> Result<Vec<Stmt>, String> {
        self.expect("{")?;
        let mut out = Vec::new();
        while !self.eat("}") {
            if self.peek().is_none() {
                return self.err("expected '}'");
            }
            out.push(self.stmt()?);
        }
        Ok(out)
    }

    fn decl_stmt(&mut self) -> Result<Decl, String> {
        let line = self.line();
        let (storage, flat, location) = self.qualifiers()?;
        let ty = self.type_spec()?;
        if self.eat(";") {
            return Ok(Decl {
                storage,
                flat,
                location,
                ty,
                ty_array: None,
                vars: Vec::new(),
                line,
            });
        }
        let ty_array = if self.eat("[") {
            let e = self.expr()?;
            self.expect("]")?;
            Some(e)
        } else {
            None
        };
        let name = self.ident()?;
        self.rest_of_decl(storage, flat, location, ty, ty_array, name, line)
    }

    fn stmt(&mut self) -> Result<Stmt, String> {
        let line = self.line();
        if self.is("{") {
            return Ok(Stmt::Block(self.block()?));
        }
        if self.eat(";") {
            return Ok(Stmt::Empty);
        }
        if self.is_word("precision") {
            self.external()?;
            return Ok(Stmt::Empty);
        }
        if self.eat_word("if") {
            self.expect("(")?;
            let c = self.expr()?;
            self.expect(")")?;
            let t = self.stmt()?;
            let e = if self.eat_word("else") {
                Some(Box::new(self.stmt()?))
            } else {
                None
            };
            return Ok(Stmt::If(c, Box::new(t), e));
        }
        if self.eat_word("for") {
            self.expect("(")?;
            let init = if self.eat(";") {
                None
            } else if self.starts_decl() {
                Some(Box::new(Stmt::Decl(self.decl_stmt()?)))
            } else {
                let e = self.expr()?;
                self.expect(";")?;
                Some(Box::new(Stmt::Expr(e, line)))
            };
            let cond = if self.is(";") {
                None
            } else {
                Some(self.expr()?)
            };
            self.expect(";")?;
            let step = if self.is(")") {
                None
            } else {
                Some(self.expr()?)
            };
            self.expect(")")?;
            let body = self.stmt()?;
            return Ok(Stmt::For(init, cond, step, Box::new(body)));
        }
        if self.eat_word("while") {
            self.expect("(")?;
            let c = self.expr()?;
            self.expect(")")?;
            let body = self.stmt()?;
            return Ok(Stmt::While(c, Box::new(body)));
        }
        if self.eat_word("do") {
            let body = self.stmt()?;
            if !self.eat_word("while") {
                return self.err("expected 'while'");
            }
            self.expect("(")?;
            let c = self.expr()?;
            self.expect(")")?;
            self.expect(";")?;
            return Ok(Stmt::DoWhile(Box::new(body), c));
        }
        if self.eat_word("switch") {
            self.expect("(")?;
            let c = self.expr()?;
            self.expect(")")?;
            let body = self.block()?;
            return Ok(Stmt::Switch(c, body));
        }
        if self.eat_word("case") {
            let e = self.expr()?;
            self.expect(":")?;
            return Ok(Stmt::Case(e));
        }
        if self.is_word("default") && matches!(self.peek_at(1), Some(Tok::Punct(":"))) {
            self.i += 2;
            return Ok(Stmt::Default);
        }
        if self.eat_word("return") {
            if self.eat(";") {
                return Ok(Stmt::Return(None, line));
            }
            let e = self.expr()?;
            self.expect(";")?;
            return Ok(Stmt::Return(Some(e), line));
        }
        if self.eat_word("break") {
            self.expect(";")?;
            return Ok(Stmt::Break);
        }
        if self.eat_word("continue") {
            self.expect(";")?;
            return Ok(Stmt::Continue);
        }
        if self.eat_word("discard") {
            self.expect(";")?;
            return Ok(Stmt::Discard);
        }
        if self.starts_decl() {
            return Ok(Stmt::Decl(self.decl_stmt()?));
        }
        let e = self.expr()?;
        self.expect(";")?;
        Ok(Stmt::Expr(e, line))
    }

    pub fn expr(&mut self) -> Result<Expr, String> {
        let mut e = self.assignment()?;
        while self.eat(",") {
            let r = self.assignment()?;
            e = Expr::Comma(Box::new(e), Box::new(r));
        }
        Ok(e)
    }

    fn assignment(&mut self) -> Result<Expr, String> {
        let lhs = self.ternary()?;
        for op in ["=", "+=", "-=", "*=", "/=", "%=", "<<=", ">>=", "&=", "|=", "^="] {
            if self.eat(op) {
                let rhs = self.assignment()?;
                return Ok(Expr::Assign(op, Box::new(lhs), Box::new(rhs)));
            }
        }
        Ok(lhs)
    }

    fn ternary(&mut self) -> Result<Expr, String> {
        let c = self.binary(1)?;
        if self.eat("?") {
            let a = self.expr()?;
            self.expect(":")?;
            let b = self.assignment()?;
            return Ok(Expr::Ternary(Box::new(c), Box::new(a), Box::new(b)));
        }
        Ok(c)
    }

    fn binary(&mut self, min: u8) -> Result<Expr, String> {
        let mut lhs = self.unary()?;
        loop {
            let Some(Tok::Punct(op)) = self.peek() else {
                break;
            };
            let op: &'static str = op;
            let pr = match op {
                "||" => 1,
                "^^" => 2,
                "&&" => 3,
                "|" => 4,
                "^" => 5,
                "&" => 6,
                "==" | "!=" => 7,
                "<" | ">" | "<=" | ">=" => 8,
                "<<" | ">>" => 9,
                "+" | "-" => 10,
                "*" | "/" | "%" => 11,
                _ => break,
            };
            if pr < min {
                break;
            }
            self.i += 1;
            let rhs = self.binary(pr + 1)?;
            lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        for op in ["++", "--"] {
            if self.eat(op) {
                let e = self.unary()?;
                return Ok(Expr::PreInc(Box::new(e), op == "++"));
            }
        }
        for op in ["-", "+", "!", "~"] {
            if self.eat(op) {
                let e = self.unary()?;
                return Ok(Expr::Unary(op, Box::new(e)));
            }
        }
        self.postfix()
    }

    fn postfix(&mut self) -> Result<Expr, String> {
        let mut e = self.primary()?;
        loop {
            if self.eat("[") {
                let i = self.expr()?;
                self.expect("]")?;
                e = Expr::Index(Box::new(e), Box::new(i));
            } else if self.eat(".") {
                let f = self.ident()?;
                // `.length()` on arrays (GLSL ES 3.00).
                if self.is("(") && f == "length" {
                    self.expect("(")?;
                    self.expect(")")?;
                    e = Expr::Call {
                        name: ".length".into(),
                        array: None,
                        args: vec![e],
                    };
                } else {
                    e = Expr::Field(Box::new(e), f);
                }
            } else if self.eat("++") {
                e = Expr::PostInc(Box::new(e), true);
            } else if self.eat("--") {
                e = Expr::PostInc(Box::new(e), false);
            } else {
                break;
            }
        }
        Ok(e)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.peek().cloned() {
            Some(Tok::Int(i)) => {
                self.i += 1;
                Ok(Expr::Int(i))
            }
            Some(Tok::UInt(i)) => {
                self.i += 1;
                Ok(Expr::UInt(i))
            }
            Some(Tok::Float(f)) => {
                self.i += 1;
                Ok(Expr::Float(f))
            }
            Some(Tok::Punct("(")) => {
                self.i += 1;
                let e = self.expr()?;
                self.expect(")")?;
                Ok(e)
            }
            Some(Tok::Ident(s)) => {
                self.i += 1;
                match s.as_str() {
                    "true" => return Ok(Expr::Bool(true)),
                    "false" => return Ok(Expr::Bool(false)),
                    _ => {}
                }
                let mut array = None;
                if self.is_type_name(&s) && self.is("[") {
                    self.i += 1;
                    if self.eat("]") {
                        array = Some(None);
                    } else {
                        let n = self.expr()?;
                        self.expect("]")?;
                        array = Some(Some(Box::new(n)));
                    }
                }
                if self.eat("(") {
                    let mut args = Vec::new();
                    if !self.eat(")") {
                        if self.is_word("void") && matches!(self.peek_at(1), Some(Tok::Punct(")")))
                        {
                            self.i += 2;
                        } else {
                            loop {
                                args.push(self.assignment()?);
                                if self.eat(")") {
                                    break;
                                }
                                self.expect(",")?;
                            }
                        }
                    }
                    return Ok(Expr::Call {
                        name: s,
                        array,
                        args,
                    });
                }
                Ok(Expr::Ident(s))
            }
            _ => self.err("expected an expression"),
        }
    }
}
