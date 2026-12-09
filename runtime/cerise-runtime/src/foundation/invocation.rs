//! NSMethodSignature, NSInvocation and message forwarding.
//!
//! Signatures come from Objective-C type encodings (as clang writes them).
//! Arguments and results move between an invocation's buffers and the CPU
//! following Apple's arm64 calling convention: integers and pointers in
//! `x0`-`x7`, floating point in `v0`-`v7`, homogeneous floating-point
//! aggregates (up to four floats or doubles) in consecutive `v` registers,
//! other aggregates of up to 16 bytes in one or two `x` registers, larger
//! ones by reference, and the rest on the stack at their natural alignment.
//! Large results come back through the buffer `x8` points at.

use std::ffi::CString;

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::ret;
use crate::objc::{self, Class, Id, Payload, Sel};
use crate::{blocks, mem};

/// A type from a type encoding.
#[derive(Clone, Debug, PartialEq)]
pub enum Ty {
    Void,
    Int { size: u8, signed: bool },
    F32,
    F64,
    Pointer,
    Object,
    Block,
    Struct(Vec<Ty>),
    Union(Vec<Ty>),
    Array(u64, Box<Ty>),
}

impl Ty {
    pub fn size(&self) -> u64 {
        match self {
            Ty::Void => 0,
            Ty::Int { size, .. } => *size as u64,
            Ty::F32 => 4,
            Ty::F64 | Ty::Pointer | Ty::Object | Ty::Block => 8,
            Ty::Struct(fields) => {
                let mut off = 0;
                for f in fields {
                    off = align_up(off, f.align()) + f.size();
                }
                align_up(off, self.align())
            }
            Ty::Union(fields) => {
                align_up(fields.iter().map(Ty::size).max().unwrap_or(0), self.align())
            }
            Ty::Array(n, t) => n * t.size(),
        }
    }

    pub fn align(&self) -> u64 {
        match self {
            Ty::Void => 1,
            Ty::Struct(f) | Ty::Union(f) => f.iter().map(Ty::align).max().unwrap_or(1),
            Ty::Array(_, t) => t.align(),
            t => t.size().max(1),
        }
    }

    /// The floating-point members of a homogeneous aggregate, if it is one.
    fn hfa(&self) -> Option<(Ty, usize)> {
        fn leaves(t: &Ty, out: &mut Vec<Ty>) -> bool {
            match t {
                Ty::F32 | Ty::F64 => {
                    out.push(t.clone());
                    true
                }
                Ty::Struct(f) => f.iter().all(|f| leaves(f, out)),
                Ty::Array(n, e) => (0..*n).all(|_| leaves(e, out)),
                _ => false,
            }
        }
        if !matches!(self, Ty::Struct(_) | Ty::Array(..)) {
            return None;
        }
        let mut v = Vec::new();
        if !leaves(self, &mut v) || v.is_empty() || v.len() > 4 || v.iter().any(|t| *t != v[0]) {
            return None;
        }
        Some((v[0].clone(), v.len()))
    }

    fn is_aggregate(&self) -> bool {
        matches!(self, Ty::Struct(_) | Ty::Union(_) | Ty::Array(..))
    }
}

fn align_up(v: u64, a: u64) -> u64 {
    v.div_ceil(a.max(1)) * a.max(1)
}

/// A method's types: the result, then the arguments (`self`, `_cmd`, ...).
#[derive(Clone, Debug)]
pub struct Signature {
    pub ret: Ty,
    pub args: Vec<Ty>,
    /// Each type's encoding, without offsets: the result first.
    pub encodings: Vec<String>,
    pub oneway: bool,
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn bump(&mut self) -> std::result::Result<u8, String> {
        let c = self.peek().ok_or("type encoding ends early")?;
        self.i += 1;
        Ok(c)
    }

    fn number(&mut self) -> u64 {
        let mut n = 0u64;
        while let Some(c @ b'0'..=b'9') = self.peek() {
            n = n * 10 + (c - b'0') as u64;
            self.i += 1;
        }
        n
    }

    fn skip_quoted(&mut self) {
        if self.peek() == Some(b'"') {
            self.i += 1;
            while let Some(c) = self.peek() {
                self.i += 1;
                if c == b'"' {
                    break;
                }
            }
        }
    }

    fn one(&mut self) -> std::result::Result<Ty, String> {
        while let Some(b'r' | b'n' | b'N' | b'o' | b'O' | b'R' | b'V' | b'A' | b'j') = self.peek() {
            self.i += 1;
        }
        let c = self.bump()?;
        Ok(match c {
            b'c' => Ty::Int {
                size: 1,
                signed: true,
            },
            b'C' | b'B' => Ty::Int {
                size: 1,
                signed: false,
            },
            b's' => Ty::Int {
                size: 2,
                signed: true,
            },
            b'S' => Ty::Int {
                size: 2,
                signed: false,
            },
            b'i' | b'l' => Ty::Int {
                size: 4,
                signed: true,
            },
            b'I' | b'L' => Ty::Int {
                size: 4,
                signed: false,
            },
            b'q' => Ty::Int {
                size: 8,
                signed: true,
            },
            b'Q' => Ty::Int {
                size: 8,
                signed: false,
            },
            b'f' => Ty::F32,
            b'd' | b'D' => Ty::F64,
            b'v' => Ty::Void,
            b'*' | b'#' | b':' | b'?' => Ty::Pointer,
            b'@' => match self.peek() {
                Some(b'?') => {
                    self.i += 1;
                    // A block's own signature may follow, in angle brackets.
                    if self.peek() == Some(b'<') {
                        let mut depth = 0;
                        while let Some(c) = self.peek() {
                            self.i += 1;
                            match c {
                                b'<' => depth += 1,
                                b'>' => {
                                    depth -= 1;
                                    if depth == 0 {
                                        break;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    Ty::Block
                }
                Some(b'"') => {
                    self.skip_quoted();
                    Ty::Object
                }
                _ => Ty::Object,
            },
            b'^' => {
                self.one()?;
                Ty::Pointer
            }
            b'b' => {
                let bits = self.number();
                Ty::Int {
                    size: bits.div_ceil(8).clamp(1, 8) as u8,
                    signed: false,
                }
            }
            b'[' => {
                let n = self.number();
                let t = self.one()?;
                if self.bump()? != b']' {
                    return Err("unterminated array".into());
                }
                Ty::Array(n, Box::new(t))
            }
            open @ (b'{' | b'(') => {
                let close = if open == b'{' { b'}' } else { b')' };
                // The name runs to `=` or the end.
                while let Some(c) = self.peek() {
                    if c == b'=' || c == close {
                        break;
                    }
                    self.i += 1;
                }
                let mut fields = Vec::new();
                if self.peek() == Some(b'=') {
                    self.i += 1;
                    loop {
                        self.skip_quoted();
                        match self.peek() {
                            Some(c) if c == close => break,
                            None => return Err("unterminated aggregate".into()),
                            _ => fields.push(self.one()?),
                        }
                    }
                }
                self.i += 1;
                if open == b'{' {
                    Ty::Struct(fields)
                } else {
                    Ty::Union(fields)
                }
            }
            other => return Err(format!("unknown type code {:?}", other as char)),
        })
    }
}

impl Signature {
    pub fn parse(types: &str) -> std::result::Result<Signature, String> {
        let mut p = Parser {
            b: types.as_bytes(),
            i: 0,
        };
        let mut all = Vec::new();
        let mut encodings = Vec::new();
        let oneway = types.starts_with('V');
        while p.peek().is_some() {
            let start = p.i;
            let t = p.one()?;
            encodings.push(types[start..p.i].to_owned());
            all.push(t);
            if p.peek() == Some(b'-') {
                p.i += 1;
            }
            p.number();
        }
        if all.is_empty() {
            return Err("empty type encoding".into());
        }
        let ret = all.remove(0);
        Ok(Signature {
            ret,
            args: all,
            encodings,
            oneway,
        })
    }
}

/// Where an argument travels.
#[derive(Clone, Debug)]
enum Loc {
    /// In `x` registers from this one, as many as its size needs.
    X(usize),
    /// In `v` registers from this one, one member each.
    V(usize, Ty, usize),
    /// On the stack at this offset.
    Stack(u64),
    /// By reference: the pointer goes where the inner location says.
    Indirect(Box<Loc>),
}

/// Assigns each argument a location, and gives the stack space used.
fn assign(args: &[Ty]) -> (Vec<Loc>, u64) {
    let (mut ngrn, mut nsrn, mut nsaa) = (0usize, 0usize, 0u64);
    let stack = |size: u64, align: u64, nsaa: &mut u64| {
        let off = align_up(*nsaa, align);
        *nsaa = off + size;
        Loc::Stack(off)
    };
    let mut locs = Vec::new();
    for t in args {
        let loc = if let Some((member, n)) = t.hfa() {
            if nsrn + n <= 8 {
                nsrn += n;
                Loc::V(nsrn - n, member, n)
            } else {
                nsrn = 8;
                stack(t.size(), t.align(), &mut nsaa)
            }
        } else if matches!(t, Ty::F32 | Ty::F64) {
            if nsrn < 8 {
                nsrn += 1;
                Loc::V(nsrn - 1, t.clone(), 1)
            } else {
                stack(t.size(), t.align(), &mut nsaa)
            }
        } else if t.is_aggregate() && t.size() > 16 {
            let inner = if ngrn < 8 {
                ngrn += 1;
                Loc::X(ngrn - 1)
            } else {
                stack(8, 8, &mut nsaa)
            };
            Loc::Indirect(Box::new(inner))
        } else {
            let regs = t.size().div_ceil(8).max(1) as usize;
            if ngrn + regs <= 8 {
                ngrn += regs;
                Loc::X(ngrn - regs)
            } else {
                ngrn = 8;
                let align = if t.is_aggregate() { 8 } else { t.align() };
                stack(t.size(), align, &mut nsaa)
            }
        };
        locs.push(loc);
    }
    (locs, align_up(nsaa, 16))
}

/// Registers and stack of a call, as raw bits.
#[derive(Default)]
struct Frame {
    x: [u64; 9],
    v: [u64; 8],
    stack: Vec<u8>,
    /// Where the stack arguments start, when reading an incoming call.
    sp: u64,
}

fn extend(bytes: &[u8], t: &Ty) -> u64 {
    let mut b = [0u8; 8];
    b[..bytes.len().min(8)].copy_from_slice(&bytes[..bytes.len().min(8)]);
    let v = u64::from_le_bytes(b);
    match *t {
        // Apple's caller widens small integers to 32 bits.
        Ty::Int { size, signed: true } if size < 4 => {
            let shift = 64 - 8 * size as u32;
            (((v << shift) as i64 >> shift) as u64) & 0xffff_ffff
        }
        _ => v,
    }
}

impl Frame {
    /// Puts `bytes` (a value of type `t`) at `loc`.
    fn put(&mut self, loc: &Loc, t: &Ty, bytes: &[u8], temps: &mut Vec<Vec<u8>>) {
        match loc {
            Loc::X(r) => {
                if t.is_aggregate() {
                    for (i, chunk) in bytes.chunks(8).enumerate() {
                        self.x[r + i] = extend(chunk, &Ty::Pointer);
                    }
                } else {
                    self.x[*r] = extend(bytes, t);
                }
            }
            Loc::V(r, member, n) => {
                let size = member.size() as usize;
                for i in 0..*n {
                    let chunk = &bytes[i * size..(i + 1) * size];
                    self.v[r + i] = extend(chunk, &Ty::Pointer);
                }
            }
            Loc::Stack(off) => {
                let end = *off as usize + bytes.len();
                if self.stack.len() < end {
                    self.stack.resize(end, 0);
                }
                self.stack[*off as usize..end].copy_from_slice(bytes);
            }
            Loc::Indirect(inner) => {
                temps.push(bytes.to_vec());
                let ptr = temps.last().unwrap().as_ptr() as u64;
                self.put(inner, &Ty::Pointer, &ptr.to_le_bytes(), temps);
            }
        }
    }

    /// Reads a value of type `t` from `loc`.
    fn get(&self, loc: &Loc, t: &Ty) -> Vec<u8> {
        let size = t.size() as usize;
        match loc {
            Loc::X(r) => {
                let regs = size.div_ceil(8).max(1);
                let mut out: Vec<u8> = (0..regs)
                    .flat_map(|i| self.x[r + i].to_le_bytes())
                    .collect();
                out.truncate(size);
                out
            }
            Loc::V(r, member, n) => {
                let m = member.size() as usize;
                (0..*n)
                    .flat_map(|i| self.v[r + i].to_le_bytes()[..m].to_vec())
                    .collect()
            }
            Loc::Stack(off) => {
                let mut out = vec![0u8; size];
                // SAFETY: the caller's stack arguments are mapped.
                unsafe {
                    std::ptr::copy_nonoverlapping(
                        (self.sp + off) as *const u8,
                        out.as_mut_ptr(),
                        size,
                    )
                };
                out
            }
            Loc::Indirect(inner) => {
                let p = u64::from_le_bytes(self.get(inner, &Ty::Pointer).try_into().unwrap());
                let mut out = vec![0u8; size];
                // SAFETY: the caller passes a pointer to its copy.
                unsafe { std::ptr::copy_nonoverlapping(p as *const u8, out.as_mut_ptr(), size) };
                out
            }
        }
    }
}

/// Reads a result of type `t` from the registers after a call (or the
/// buffer at `indirect`).
fn read_result(m: &dyn Machine, t: &Ty, indirect: u64) -> Vec<u8> {
    let size = t.size() as usize;
    let mut f = Frame::default();
    for (i, x) in f.x.iter_mut().take(2).enumerate() {
        *x = m.x(i);
    }
    for (i, v) in f.v.iter_mut().take(4).enumerate() {
        *v = m.d(i).to_bits();
    }
    match result_loc(t) {
        Some(loc) => f.get(&loc, t),
        None if size == 0 => Vec::new(),
        None => {
            let mut out = vec![0u8; size];
            // SAFETY: the callee filled the caller's buffer.
            unsafe { std::ptr::copy_nonoverlapping(indirect as *const u8, out.as_mut_ptr(), size) };
            out
        }
    }
}

/// Where a result of type `t` comes back: registers, or `None` for the
/// `x8` buffer (or nothing).
fn result_loc(t: &Ty) -> Option<Loc> {
    if *t == Ty::Void {
        return None;
    }
    if let Some((member, n)) = t.hfa() {
        return Some(Loc::V(0, member, n));
    }
    match t {
        Ty::F32 | Ty::F64 => Some(Loc::V(0, t.clone(), 1)),
        t if t.is_aggregate() && t.size() > 16 => None,
        _ => Some(Loc::X(0)),
    }
}

/// Puts a result into the registers (or the buffer at `indirect`).
fn write_result(m: &mut dyn Machine, t: &Ty, bytes: &[u8], indirect: u64) {
    match result_loc(t) {
        Some(loc) => {
            let mut f = Frame::default();
            f.put(&loc, t, bytes, &mut Vec::new());
            for (i, &x) in f.x.iter().take(2).enumerate() {
                m.set_x(i, x);
            }
            if let Loc::V(_, _, n) = loc {
                for (i, &v) in f.v.iter().take(n).enumerate() {
                    m.set_d(i, f64::from_bits(v));
                }
            }
        }
        None if !bytes.is_empty() && indirect != 0 => {
            // SAFETY: the caller passed a buffer for the result in x8.
            unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), indirect as *mut u8, bytes.len())
            };
        }
        None => {}
    }
}

// ---- NSMethodSignature -------------------------------------------------------

#[derive(Default)]
struct SignatureData {
    sig: Option<Signature>,
    strings: Vec<CString>,
}

impl Payload for SignatureData {
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

crate::process_local! {
    static CLASSES: crate::process::Cell<(Class, Class)> = const { crate::process::Cell::new((0, 0)) };
}

/// A new autoreleased NSMethodSignature for `types`, or nil if they don't
/// parse.
pub fn signature_object(types: &str) -> Id {
    let Ok(sig) = Signature::parse(types) else {
        return 0;
    };
    let obj = objc::create_instance(CLASSES.with(|c| c.get()).0);
    let strings = sig
        .encodings
        .iter()
        .map(|e| CString::new(e.as_str()).unwrap_or_default())
        .collect();
    objc::payload(obj, |d: &mut SignatureData| {
        d.sig = Some(sig);
        d.strings = strings;
    });
    objc::autorelease(obj)
}

fn signature_of(obj: Id) -> Result<Signature> {
    objc::try_payload(obj, |d: &mut SignatureData| d.sig.clone())
        .flatten()
        .ok_or_else(|| Trap::Crash(format!("{obj:#x} is not an NSMethodSignature")))
}

fn sig_string(obj: Id, i: usize) -> u64 {
    objc::try_payload(obj, |d: &mut SignatureData| {
        d.strings.get(i).map(|s| s.as_ptr() as u64)
    })
    .flatten()
    .unwrap_or(0)
}

fn sig_with_types(m: &mut dyn Machine) -> Result<()> {
    // SAFETY: a C string.
    let types = unsafe { mem::cstr(m.x(2)) };
    ret(m, signature_object(&types))
}

fn sig_arg_count(m: &mut dyn Machine) -> Result<()> {
    let n = signature_of(m.x(0))?.args.len() as u64;
    ret(m, n)
}

fn sig_arg_type(m: &mut dyn Machine) -> Result<()> {
    let (obj, i) = (m.x(0), m.x(2) as usize);
    if i >= signature_of(obj)?.args.len() {
        return Err(Trap::Crash(format!(
            "-[NSMethodSignature getArgumentTypeAtIndex:]: index ({i}) out of bounds"
        )));
    }
    ret(m, sig_string(obj, i + 1))
}

fn sig_return_type(m: &mut dyn Machine) -> Result<()> {
    let s = sig_string(m.x(0), 0);
    ret(m, s)
}

fn sig_return_length(m: &mut dyn Machine) -> Result<()> {
    let n = signature_of(m.x(0))?.ret.size();
    ret(m, n)
}

fn sig_frame_length(m: &mut dyn Machine) -> Result<()> {
    let sig = signature_of(m.x(0))?;
    let (_, stack) = assign(&sig.args);
    // The register save area (x0-x7, v0-v7) plus the stack arguments.
    ret(m, 8 * 8 + 8 * 16 + stack)
}

fn sig_is_oneway(m: &mut dyn Machine) -> Result<()> {
    let v = signature_of(m.x(0))?.oneway as u64;
    ret(m, v)
}

// ---- NSInvocation ----------------------------------------------------------------

#[derive(Default)]
struct InvocationData {
    signature: Id,
    sig: Option<Signature>,
    args: Vec<Vec<u8>>,
    result: Vec<u8>,
    retained: bool,
    /// Objects and blocks retained for the arguments, and C strings copied.
    held: Vec<Id>,
}

impl Payload for InvocationData {
    fn references(&self) -> Vec<Id> {
        let mut v = self.held.clone();
        v.push(self.signature);
        v.retain(|&o| o != 0);
        v
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn new_invocation(signature: Id) -> Result<Id> {
    let sig = signature_of(signature)?;
    let obj = objc::create_instance(CLASSES.with(|c| c.get()).1);
    let args = sig
        .args
        .iter()
        .map(|t| vec![0u8; t.size() as usize])
        .collect();
    let result = vec![0u8; sig.ret.size() as usize];
    objc::payload(obj, |d: &mut InvocationData| {
        *d = InvocationData {
            signature: objc::retain(signature),
            sig: Some(sig),
            args,
            result,
            retained: false,
            held: Vec::new(),
        }
    });
    Ok(obj)
}

fn with_inv<R>(obj: Id, f: impl FnOnce(&mut InvocationData) -> R) -> Result<R> {
    objc::try_payload(obj, f).ok_or_else(|| Trap::Crash(format!("{obj:#x} is not an NSInvocation")))
}

fn word(bytes: &[u8]) -> u64 {
    let mut b = [0u8; 8];
    b[..bytes.len().min(8)].copy_from_slice(&bytes[..bytes.len().min(8)]);
    u64::from_le_bytes(b)
}

/// Retains an object argument (or copies a block one) if the invocation
/// holds its arguments.
fn hold(m: &mut dyn Machine, obj: Id, i: usize) -> Result<()> {
    let (retained, t) = with_inv(obj, |d| {
        (
            d.retained,
            d.sig.as_ref().and_then(|s| s.args.get(i).cloned()),
        )
    })?;
    if !retained {
        return Ok(());
    }
    let v = with_inv(obj, |d| word(&d.args[i]))?;
    let held = match t {
        Some(Ty::Object) if v != 0 => objc::retain(v),
        Some(Ty::Block) if v != 0 => {
            let b = blocks::copy(m, v)?;
            with_inv(obj, |d| d.args[i] = b.to_le_bytes().to_vec())?;
            b
        }
        _ => return Ok(()),
    };
    with_inv(obj, |d| d.held.push(held))
}

fn inv_with_signature(m: &mut dyn Machine) -> Result<()> {
    let sig = m.x(2);
    if sig == 0 {
        return Err(Trap::Crash(
            "+[NSInvocation invocationWithMethodSignature:]: method signature argument cannot be nil".into(),
        ));
    }
    let obj = new_invocation(sig)?;
    ret(m, objc::autorelease(obj))
}

fn set_argument(m: &mut dyn Machine) -> Result<()> {
    let (obj, ptr, i) = (m.x(0), m.x(2), m.x(3) as usize);
    let n = with_inv(obj, |d| d.args.len())?;
    if i >= n {
        return Err(Trap::Crash(format!(
            "-[NSInvocation setArgument:atIndex:]: index ({i}) out of bounds [-1, {}]",
            n as i64 - 1
        )));
    }
    with_inv(obj, |d| {
        let len = d.args[i].len();
        // SAFETY: the caller passes a value of the argument's size.
        unsafe { std::ptr::copy_nonoverlapping(ptr as *const u8, d.args[i].as_mut_ptr(), len) };
    })?;
    hold(m, obj, i)
}

fn get_argument(m: &mut dyn Machine) -> Result<()> {
    let (obj, ptr, i) = (m.x(0), m.x(2), m.x(3) as usize);
    with_inv(obj, |d| {
        if let Some(a) = d.args.get(i) {
            // SAFETY: the caller passes room for the argument.
            unsafe { std::ptr::copy_nonoverlapping(a.as_ptr(), ptr as *mut u8, a.len()) };
        }
    })
}

fn set_return(m: &mut dyn Machine) -> Result<()> {
    let (obj, ptr) = (m.x(0), m.x(2));
    with_inv(obj, |d| {
        let len = d.result.len();
        // SAFETY: the caller passes a value of the result's size.
        unsafe { std::ptr::copy_nonoverlapping(ptr as *const u8, d.result.as_mut_ptr(), len) };
    })
}

fn get_return(m: &mut dyn Machine) -> Result<()> {
    let (obj, ptr) = (m.x(0), m.x(2));
    with_inv(obj, |d| {
        // SAFETY: the caller passes room for the result.
        unsafe { std::ptr::copy_nonoverlapping(d.result.as_ptr(), ptr as *mut u8, d.result.len()) };
    })
}

fn retain_arguments(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let (already, n) = with_inv(obj, |d| {
        (std::mem::replace(&mut d.retained, true), d.args.len())
    })?;
    if already {
        return Ok(());
    }
    for i in 0..n {
        hold(m, obj, i)?;
    }
    Ok(())
}

fn arg_word(m: &mut dyn Machine, i: usize) -> Result<()> {
    let v = with_inv(m.x(0), |d| d.args.get(i).map(|a| word(a)).unwrap_or(0))?;
    ret(m, v)
}

fn set_arg_word(m: &mut dyn Machine, i: usize) -> Result<()> {
    let (obj, v) = (m.x(0), m.x(2));
    with_inv(obj, |d| {
        if let Some(a) = d.args.get_mut(i) {
            let n = a.len();
            a.copy_from_slice(&v.to_le_bytes()[..n]);
        }
    })?;
    hold(m, obj, i)
}

/// The address of `objc_msgSend`, which `invoke` calls so that nil targets
/// and forwarding behave as a send does.
fn msg_send() -> u64 {
    match crate::exports::lookup("_objc_msgSend") {
        Some(crate::exports::Export::Function(a)) => a,
        _ => unreachable!("objc_msgSend is exported"),
    }
}

/// Calls `[target selector ...]` with the invocation's arguments and keeps
/// the result.
fn invoke(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let (sig, args) = with_inv(obj, |d| (d.sig.clone(), d.args.clone()))?;
    let sig = sig.ok_or_else(|| Trap::Crash("NSInvocation without a signature".into()))?;
    if word(&args[0]) == 0 {
        return with_inv(obj, |d| d.result.fill(0));
    }
    let (locs, _) = assign(&sig.args);
    let mut f = Frame::default();
    let mut temps = Vec::new();
    for ((loc, t), bytes) in locs.iter().zip(&sig.args).zip(&args) {
        f.put(loc, t, bytes, &mut temps);
    }
    let mut buffer = vec![0u8; sig.ret.size() as usize];
    let indirect = if result_loc(&sig.ret).is_none() && !buffer.is_empty() {
        buffer.as_mut_ptr() as u64
    } else {
        0
    };
    m.set_x(8, indirect);
    let d: Vec<f64> = f.v.iter().map(|&b| f64::from_bits(b)).collect();
    m.call_with_stack(msg_send(), &f.x[..8], &d, &f.stack)?;
    let result = read_result(m, &sig.ret, indirect);
    with_inv(obj, |d| d.result = result)
}

fn inv_invoke(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    invoke(m, obj)
}

fn inv_invoke_with_target(m: &mut dyn Machine) -> Result<()> {
    let (obj, target) = (m.x(0), m.x(2));
    m.set_x(2, target);
    set_arg_word(m, 0)?;
    invoke(m, obj)
}

// ---- Forwarding ----------------------------------------------------------------

/// What `objc_msgSend` does with a selector the receiver's class doesn't
/// implement, as libobjc does: let the class add it
/// (`+resolveInstanceMethod:`), send it to another object
/// (`-forwardingTargetForSelector:`), or package it as an NSInvocation for
/// `-forwardInvocation:`. Otherwise the selector is unrecognized.
pub(crate) fn forward(m: &mut dyn Machine, recv: Id, sel: Sel) -> Result<()> {
    let mut frame = Frame {
        sp: m.sp(),
        ..Frame::default()
    };
    for (i, x) in frame.x.iter_mut().take(9).enumerate() {
        *x = m.x(i);
    }
    for (i, v) in frame.v.iter_mut().take(8).enumerate() {
        *v = m.d(i).to_bits();
    }
    let restore = |m: &mut dyn Machine, f: &Frame| {
        for (i, &x) in f.x.iter().take(9).enumerate() {
            m.set_x(i, x);
        }
        for (i, &v) in f.v.iter().take(8).enumerate() {
            m.set_d(i, f64::from_bits(v));
        }
    };
    let cls = objc::isa(recv);
    let meta = objc::is_metaclass(cls);
    let class_obj = if meta { recv } else { cls };
    let resolver = if meta {
        "resolveClassMethod:"
    } else {
        "resolveInstanceMethod:"
    };
    if objc::responds_to(class_obj, objc::sel(resolver)) {
        objc::send(m, class_obj, resolver, &[sel])?;
        if let Some(imp) = objc::lookup(cls, sel) {
            restore(m, &frame);
            m.tail_call(imp);
            return Ok(());
        }
    }
    if objc::responds_to(recv, objc::sel("forwardingTargetForSelector:")) {
        let target = objc::send(m, recv, "forwardingTargetForSelector:", &[sel])?;
        if target != 0 && target != recv {
            restore(m, &frame);
            m.set_x(0, target);
            m.tail_call(msg_send());
            return Ok(());
        }
    }
    if objc::responds_to(recv, objc::sel("methodSignatureForSelector:")) {
        let signature = objc::send(m, recv, "methodSignatureForSelector:", &[sel])?;
        if signature != 0 {
            let sig = signature_of(signature)?;
            let inv = new_invocation(signature)?;
            let (locs, _) = assign(&sig.args);
            let args: Vec<Vec<u8>> = locs
                .iter()
                .zip(&sig.args)
                .map(|(l, t)| frame.get(l, t))
                .collect();
            with_inv(inv, |d| d.args = args)?;
            let token = objc::pool_push();
            let sent = objc::send(m, recv, "forwardInvocation:", &[inv]);
            objc::pool_pop(m, token)?;
            sent?;
            let result = with_inv(inv, |d| d.result.clone())?;
            objc::release(m, inv)?;
            write_result(m, &sig.ret, &result, frame.x[8]);
            return Ok(());
        }
    }
    // As on iOS, an unrecognized selector raises NSInvalidArgumentException.
    let Trap::Crash(reason) = objc::unrecognized_selector(recv, sel) else {
        unreachable!()
    };
    restore(m, &frame);
    // A debugging aid for bringing up an app: with
    // CERISE_LENIENT_SELECTORS set, log the selector and return nil/0, so
    // one run lists every missing method instead of stopping at the first.
    if crate::host::switch("CERISE_LENIENT_SELECTORS") {
        crate::env::log(&format!("cerise: lenient: {reason}"));
        m.set_x(0, 0);
        m.set_x(1, 0);
        m.set_d(0, 0.0);
        return Ok(());
    }
    super::exception::raise(m, super::exception::INVALID_ARGUMENT, &reason)
}

// ---- NSObject's side ------------------------------------------------------------------

fn method_signature(m: &mut dyn Machine) -> Result<()> {
    let (obj, sel) = (m.x(0), m.x(2));
    let types = objc::method_types(objc::isa(obj), sel);
    // SAFETY: method types are C strings in an image or the runtime.
    let sig = types
        .map(|t| signature_object(&unsafe { mem::cstr(t) }))
        .unwrap_or(0);
    ret(m, sig)
}

fn instance_method_signature(m: &mut dyn Machine) -> Result<()> {
    let (cls, sel) = (m.x(0), m.x(2));
    let types = objc::method_types(cls, sel);
    // SAFETY: as above.
    let sig = types
        .map(|t| signature_object(&unsafe { mem::cstr(t) }))
        .unwrap_or(0);
    ret(m, sig)
}

fn forward_invocation(m: &mut dyn Machine) -> Result<()> {
    let (obj, inv) = (m.x(0), m.x(2));
    let sel = with_inv(inv, |d| d.args.get(1).map(|a| word(a)).unwrap_or(0))?;
    Err(objc::unrecognized_selector(obj, sel))
}

fn does_not_recognize(m: &mut dyn Machine) -> Result<()> {
    Err(objc::unrecognized_selector(m.x(0), m.x(2)))
}

pub(crate) fn setup(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let signature = define_class("NSMethodSignature", Some(nsobject), true);
    let invocation = define_class("NSInvocation", Some(nsobject), true);
    CLASSES.with(|c| c.set((signature, invocation)));
    cm(signature, "signatureWithObjCTypes:", sig_with_types);
    for (sel, f) in [
        ("numberOfArguments", sig_arg_count as HostFn),
        ("getArgumentTypeAtIndex:", sig_arg_type),
        ("methodReturnType", sig_return_type),
        ("methodReturnLength", sig_return_length),
        ("frameLength", sig_frame_length),
        ("isOneway", sig_is_oneway),
    ] {
        im(signature, sel, f);
    }
    cm(
        invocation,
        "invocationWithMethodSignature:",
        inv_with_signature,
    );
    for (sel, f) in [
        (
            "methodSignature",
            (|m| {
                let s = with_inv(m.x(0), |d| d.signature)?;
                ret(m, s)
            }) as HostFn,
        ),
        ("target", |m| arg_word(m, 0)),
        ("setTarget:", |m| set_arg_word(m, 0)),
        ("selector", |m| arg_word(m, 1)),
        ("setSelector:", |m| set_arg_word(m, 1)),
        ("setArgument:atIndex:", set_argument),
        ("getArgument:atIndex:", get_argument),
        ("setReturnValue:", set_return),
        ("getReturnValue:", get_return),
        ("retainArguments", retain_arguments),
        ("argumentsRetained", |m| {
            let r = with_inv(m.x(0), |d| d.retained)?;
            ret(m, r as u64)
        }),
        ("invoke", inv_invoke),
        ("invokeWithTarget:", inv_invoke_with_target),
    ] {
        im(invocation, sel, f);
    }

    im(nsobject, "methodSignatureForSelector:", method_signature);
    im(nsobject, "forwardInvocation:", forward_invocation);
    im(nsobject, "doesNotRecognizeSelector:", does_not_recognize);
    cm(
        nsobject,
        "instanceMethodSignatureForSelector:",
        instance_method_signature,
    );
    cm(nsobject, "methodSignatureForSelector:", method_signature);
    cm(nsobject, "resolveInstanceMethod:", |m| ret(m, 0));
    cm(nsobject, "resolveClassMethod:", |m| ret(m, 0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nsobject_methods_have_signatures() {
        crate::setup();
        let nsobject = objc::class_named("NSObject").unwrap();
        let types = objc::method_types(nsobject, objc::sel("isKindOfClass:")).unwrap();
        // SAFETY: method types are C strings.
        assert_eq!(unsafe { mem::cstr(types) }, "B24@0:8#16");
        // Subclasses inherit them.
        let string = objc::class_named("NSString").unwrap();
        assert!(objc::method_types(string, objc::sel("respondsToSelector:")).is_some());
    }

    #[test]
    fn parses_method_types() {
        let s = Signature::parse("v24@0:8@\"NSString\"16").unwrap();
        assert_eq!(s.ret, Ty::Void);
        assert_eq!(s.args, vec![Ty::Object, Ty::Pointer, Ty::Object]);
        assert_eq!(s.encodings[3], "@\"NSString\"");
        let s = Signature::parse("{CGRect={CGPoint=dd}{CGSize=dd}}16@0:8").unwrap();
        assert_eq!(s.ret.size(), 32);
        assert_eq!(s.ret.hfa(), Some((Ty::F64, 4)));
        let s = Signature::parse("B32@0:8@?<v@?@>16r^{_NSRange=QQ}24").unwrap();
        assert_eq!(s.args[2], Ty::Block);
        assert_eq!(s.args[3], Ty::Pointer);
    }

    #[test]
    fn assigns_registers_and_stack() {
        let p = Ty::Pointer;
        let mut args = vec![p.clone(); 9];
        args.push(Ty::Int {
            size: 1,
            signed: true,
        });
        args.push(Ty::F64);
        let (locs, stack) = assign(&args);
        assert!(matches!(locs[7], Loc::X(7)));
        assert!(matches!(locs[8], Loc::Stack(0)));
        assert!(matches!(locs[9], Loc::Stack(8)));
        assert!(matches!(locs[10], Loc::V(0, _, 1)));
        assert_eq!(stack, 16);
        let big = Ty::Struct(vec![
            Ty::Int {
                size: 8,
                signed: true
            };
            3
        ]);
        let (locs, _) = assign(&[p, big]);
        assert!(matches!(&locs[1], Loc::Indirect(inner) if matches!(**inner, Loc::X(1))));
    }
}
