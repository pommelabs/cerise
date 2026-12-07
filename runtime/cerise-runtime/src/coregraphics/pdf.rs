//! A PDF reader for drawing pages: the object syntax (ISO 32000-1 §7.3),
//! indirect objects including those packed in object streams (§7.5.7),
//! Flate-compressed streams (§7.4.4), the page tree (§7.7.3) and the
//! content operators that draw vector graphics (§8): paths, fills,
//! strokes, clips, colours, transforms, graphics state parameter
//! dictionaries and form XObjects. Text and images are not drawn.
//!
//! Apps reach it through PDFKit (`PDFDocument`/`PDFPage`): Firefox for iOS
//! draws its DuckDuckGo and Perplexity search engine icons, which are PDFs,
//! with `PDFPage.draw(with:to:)`.

use std::collections::HashMap;
use std::io::Read;

use super::path::Affine;
use crate::graphics::{Color, PathEl, Point, Rect};

/// A PDF object.
#[derive(Clone, Debug, PartialEq)]
pub enum Obj {
    Null,
    Bool(bool),
    Num(f64),
    Str(Vec<u8>),
    Name(String),
    Array(Vec<Obj>),
    Dict(Dict),
    Ref(u32),
    /// A stream: its dictionary and its bytes as stored (still encoded).
    Stream(Dict, Vec<u8>),
}

pub type Dict = HashMap<String, Obj>;

impl Obj {
    fn num(&self) -> Option<f64> {
        match self {
            Obj::Num(n) => Some(*n),
            _ => None,
        }
    }
    fn name(&self) -> Option<&str> {
        match self {
            Obj::Name(n) => Some(n),
            _ => None,
        }
    }
    fn dict(&self) -> Option<&Dict> {
        match self {
            Obj::Dict(d) | Obj::Stream(d, _) => Some(d),
            _ => None,
        }
    }
}

fn is_white(c: u8) -> bool {
    matches!(c, 0 | 9 | 10 | 12 | 13 | b' ')
}

fn is_delim(c: u8) -> bool {
    matches!(
        c,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

/// A token of the object or content syntax.
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Obj(Obj),
    /// A keyword: `obj`, `R`, `stream`, or a content operator.
    Word(String),
    ArrayOpen,
    ArrayClose,
    DictOpen,
    DictClose,
}

struct Lexer<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> Lexer<'a> {
    fn new(s: &'a [u8], i: usize) -> Self {
        Lexer { s, i }
    }

    fn skip_white(&mut self) {
        while self.i < self.s.len() {
            let c = self.s[self.i];
            if is_white(c) {
                self.i += 1;
            } else if c == b'%' {
                while self.i < self.s.len() && !matches!(self.s[self.i], b'\r' | b'\n') {
                    self.i += 1;
                }
            } else {
                break;
            }
        }
    }

    fn word(&mut self) -> &'a [u8] {
        let start = self.i;
        while self.i < self.s.len() && !is_white(self.s[self.i]) && !is_delim(self.s[self.i]) {
            self.i += 1;
        }
        &self.s[start..self.i]
    }

    fn token(&mut self) -> Option<Tok> {
        self.skip_white();
        let c = *self.s.get(self.i)?;
        match c {
            b'[' => {
                self.i += 1;
                Some(Tok::ArrayOpen)
            }
            b']' => {
                self.i += 1;
                Some(Tok::ArrayClose)
            }
            b'<' if self.s.get(self.i + 1) == Some(&b'<') => {
                self.i += 2;
                Some(Tok::DictOpen)
            }
            b'>' if self.s.get(self.i + 1) == Some(&b'>') => {
                self.i += 2;
                Some(Tok::DictClose)
            }
            b'<' => {
                self.i += 1;
                let mut digits = Vec::new();
                while let Some(&c) = self.s.get(self.i) {
                    self.i += 1;
                    if c == b'>' {
                        break;
                    }
                    if c.is_ascii_hexdigit() {
                        digits.push(c);
                    }
                }
                if digits.len() % 2 == 1 {
                    digits.push(b'0');
                }
                let bytes = digits
                    .chunks(2)
                    .map(|p| {
                        let h = |d: u8| (d as char).to_digit(16).unwrap_or(0) as u8;
                        h(p[0]) << 4 | h(p[1])
                    })
                    .collect();
                Some(Tok::Obj(Obj::Str(bytes)))
            }
            b'(' => Some(Tok::Obj(Obj::Str(self.literal()))),
            b'/' => {
                self.i += 1;
                let raw = self.word();
                // `#xx` escapes a byte in a name.
                let mut name = Vec::new();
                let mut k = 0;
                while k < raw.len() {
                    let hex = raw
                        .get(k + 1..k + 3)
                        .and_then(|h| std::str::from_utf8(h).ok())
                        .and_then(|h| u8::from_str_radix(h, 16).ok());
                    if let (b'#', Some(b)) = (raw[k], hex) {
                        name.push(b);
                        k += 3;
                        continue;
                    }
                    name.push(raw[k]);
                    k += 1;
                }
                Some(Tok::Obj(Obj::Name(
                    String::from_utf8_lossy(&name).into_owned(),
                )))
            }
            b')' | b'>' | b'{' | b'}' => {
                self.i += 1;
                Some(Tok::Word((c as char).to_string()))
            }
            _ => {
                let w = self.word();
                if w.is_empty() {
                    self.i += 1;
                    return Some(Tok::Word(String::new()));
                }
                let first = w[0];
                if first.is_ascii_digit() || matches!(first, b'+' | b'-' | b'.') {
                    if let Some(n) = std::str::from_utf8(w)
                        .ok()
                        .and_then(|t| t.parse::<f64>().ok())
                    {
                        return Some(Tok::Obj(Obj::Num(n)));
                    }
                    // A number like `-.5` or `4.` parses; others are words.
                }
                Some(match w {
                    b"true" => Tok::Obj(Obj::Bool(true)),
                    b"false" => Tok::Obj(Obj::Bool(false)),
                    b"null" => Tok::Obj(Obj::Null),
                    _ => Tok::Word(String::from_utf8_lossy(w).into_owned()),
                })
            }
        }
    }

    /// A literal string, `(` already next: balanced parentheses and
    /// backslash escapes (§7.3.4.2).
    fn literal(&mut self) -> Vec<u8> {
        self.i += 1;
        let mut out = Vec::new();
        let mut depth = 1;
        while let Some(&c) = self.s.get(self.i) {
            self.i += 1;
            match c {
                b'(' => {
                    depth += 1;
                    out.push(c);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    out.push(c);
                }
                b'\\' => {
                    let Some(&e) = self.s.get(self.i) else { break };
                    self.i += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'0'..=b'7' => {
                            let mut v = u32::from(e - b'0');
                            for _ in 0..2 {
                                match self.s.get(self.i) {
                                    Some(&d @ b'0'..=b'7') => {
                                        v = v * 8 + u32::from(d - b'0');
                                        self.i += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push(v as u8);
                        }
                        b'\r' => {
                            if self.s.get(self.i) == Some(&b'\n') {
                                self.i += 1;
                            }
                        }
                        b'\n' => {}
                        _ => out.push(e),
                    }
                }
                _ => out.push(c),
            }
        }
        out
    }

    /// Parses one object, given its first token. Turns `n g R` into a
    /// reference and a dictionary followed by `stream` into a stream.
    fn object(&mut self, first: Tok) -> Option<Obj> {
        match first {
            Tok::Obj(Obj::Num(n)) => {
                // `n g R`?
                let save = self.i;
                if let Some(Tok::Obj(Obj::Num(_))) = self.token() {
                    if let Some(Tok::Word(w)) = self.token() {
                        if w == "R" && n >= 0.0 {
                            return Some(Obj::Ref(n as u32));
                        }
                    }
                }
                self.i = save;
                Some(Obj::Num(n))
            }
            Tok::Obj(o) => Some(o),
            Tok::ArrayOpen => {
                let mut items = Vec::new();
                loop {
                    match self.token()? {
                        Tok::ArrayClose => break,
                        t => items.push(self.object(t)?),
                    }
                }
                Some(Obj::Array(items))
            }
            Tok::DictOpen => {
                let mut d = Dict::new();
                loop {
                    match self.token()? {
                        Tok::DictClose => break,
                        Tok::Obj(Obj::Name(k)) => {
                            let t = self.token()?;
                            if t == Tok::DictClose {
                                break;
                            }
                            d.insert(k, self.object(t)?);
                        }
                        _ => {}
                    }
                }
                // A stream follows its dictionary.
                let save = self.i;
                if let Some(Tok::Word(w)) = self.token() {
                    if w == "stream" {
                        return Some(self.stream_body(d));
                    }
                }
                self.i = save;
                Some(Obj::Dict(d))
            }
            _ => None,
        }
    }

    /// The bytes after `stream`, by its /Length when that is a number that
    /// lands on `endstream`, else up to `endstream`.
    fn stream_body(&mut self, d: Dict) -> Obj {
        if self.s.get(self.i) == Some(&b'\r') {
            self.i += 1;
        }
        if self.s.get(self.i) == Some(&b'\n') {
            self.i += 1;
        }
        let start = self.i;
        let by_length = d
            .get("Length")
            .and_then(Obj::num)
            .map(|n| start + n as usize)
            .filter(|&end| {
                end <= self.s.len() && {
                    let mut l = Lexer::new(self.s, end);
                    matches!(l.token(), Some(Tok::Word(w)) if w == "endstream")
                }
            });
        let end = by_length.unwrap_or_else(|| {
            find(self.s, b"endstream", start).map_or(self.s.len(), |e| {
                // Drop the end-of-line before `endstream`.
                let mut e = e;
                if e > start && self.s[e - 1] == b'\n' {
                    e -= 1;
                }
                if e > start && self.s[e - 1] == b'\r' {
                    e -= 1;
                }
                e
            })
        });
        let data = self.s[start..end].to_vec();
        self.i = end;
        let mut l = Lexer::new(self.s, self.i);
        if matches!(l.token(), Some(Tok::Word(w)) if w == "endstream") {
            self.i = l.i;
        }
        Obj::Stream(d, data)
    }
}

fn find(s: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    s.get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + from)
}

/// A stream's decoded bytes: Flate (with no predictor) or unfiltered.
/// Other filters aren't supported.
pub fn decode(d: &Dict, data: &[u8]) -> Option<Vec<u8>> {
    let filters: Vec<&str> = match d.get("Filter") {
        None => vec![],
        Some(Obj::Name(n)) => vec![n.as_str()],
        Some(Obj::Array(a)) => a.iter().filter_map(Obj::name).collect(),
        _ => return None,
    };
    let mut out = data.to_vec();
    for f in filters {
        match f {
            "FlateDecode" | "Fl" => {
                let mut z = flate2::read::ZlibDecoder::new(&out[..]);
                let mut v = Vec::new();
                // A stream cut short still gives what it decoded.
                if z.read_to_end(&mut v).is_err() && v.is_empty() {
                    return None;
                }
                out = v;
            }
            _ => return None,
        }
    }
    Some(out)
}

/// A parsed document: its objects by number, and its pages in order.
pub struct Document {
    objects: HashMap<u32, Obj>,
    pages: Vec<Dict>,
}

impl Document {
    /// Reads every `n g obj` in the file, later ones replacing earlier
    /// ones as incremental updates do, then the objects packed in object
    /// streams that weren't also written plainly. Cross-reference tables
    /// aren't needed to find objects this way.
    pub fn parse(bytes: &[u8]) -> Option<Document> {
        if !bytes.starts_with(b"%PDF") && find(bytes, b"%PDF-", 0).is_none_or(|i| i > 1024) {
            return None;
        }
        let mut objects = HashMap::new();
        let mut i = 0;
        while let Some(at) = find(bytes, b"obj", i) {
            i = at + 3;
            // `obj` as a word, after `n g`.
            if bytes
                .get(at + 3)
                .is_some_and(|&c| !is_white(c) && !is_delim(c))
            {
                continue;
            }
            let Some((num, _)) = header_before(bytes, at) else {
                continue;
            };
            let mut l = Lexer::new(bytes, at + 3);
            let Some(t) = l.token() else { break };
            if let Some(o) = l.object(t) {
                objects.insert(num, o);
                i = l.i.max(i);
            }
        }
        // Object streams (§7.5.7).
        let streams: Vec<(Dict, Vec<u8>)> = objects
            .values()
            .filter_map(|o| match o {
                Obj::Stream(d, data) if d.get("Type").and_then(Obj::name) == Some("ObjStm") => {
                    Some((d.clone(), data.clone()))
                }
                _ => None,
            })
            .collect();
        for (d, data) in streams {
            let Some(body) = decode(&d, &data) else {
                continue;
            };
            let n = d.get("N").and_then(Obj::num).unwrap_or(0.0) as usize;
            let first = d.get("First").and_then(Obj::num).unwrap_or(0.0) as usize;
            let mut l = Lexer::new(&body, 0);
            let mut entries = Vec::new();
            for _ in 0..n {
                let (Some(Tok::Obj(Obj::Num(num))), Some(Tok::Obj(Obj::Num(off)))) =
                    (l.token(), l.token())
                else {
                    break;
                };
                entries.push((num as u32, off as usize));
            }
            for (num, off) in entries {
                let mut l = Lexer::new(&body, first + off);
                if let Some(t) = l.token() {
                    if let Some(o) = l.object(t) {
                        objects.entry(num).or_insert(o);
                    }
                }
            }
        }
        let mut doc = Document {
            objects,
            pages: Vec::new(),
        };
        let root = doc.catalog()?;
        let pages = root.get("Pages").cloned()?;
        let mut out = Vec::new();
        doc.collect_pages(&pages, &Dict::new(), &mut out, 0);
        doc.pages = out;
        Some(doc)
    }

    /// The catalog: the trailer's (or cross-reference stream's) /Root, or
    /// any /Type /Catalog dictionary.
    fn catalog(&self) -> Option<Dict> {
        let by_type = |t: &str| {
            self.objects
                .values()
                .filter_map(Obj::dict)
                .find(|d| d.get("Type").and_then(Obj::name) == Some(t))
                .cloned()
        };
        by_type("Catalog").or_else(|| {
            let xref = by_type("XRef")?;
            self.resolve(xref.get("Root")?).dict().cloned()
        })
    }

    /// Follows a reference to its object.
    pub fn resolve<'a>(&'a self, o: &'a Obj) -> &'a Obj {
        let mut o = o;
        for _ in 0..32 {
            match o {
                Obj::Ref(n) => o = self.objects.get(n).unwrap_or(&Obj::Null),
                _ => return o,
            }
        }
        &Obj::Null
    }

    fn get<'a>(&'a self, d: &'a Dict, key: &str) -> Option<&'a Obj> {
        d.get(key).map(|o| self.resolve(o))
    }

    /// Walks the page tree, passing the inheritable attributes down.
    fn collect_pages(&self, node: &Obj, inherited: &Dict, out: &mut Vec<Dict>, depth: u32) {
        if depth > 32 {
            return;
        }
        let Some(d) = self.resolve(node).dict() else {
            return;
        };
        let mut attrs = inherited.clone();
        for key in ["Resources", "MediaBox", "CropBox", "Rotate"] {
            if let Some(v) = d.get(key) {
                attrs.insert(key.to_string(), v.clone());
            }
        }
        match d.get("Kids").map(|k| self.resolve(k)) {
            Some(Obj::Array(kids)) => {
                for k in kids {
                    self.collect_pages(k, &attrs, out, depth + 1);
                }
            }
            _ => {
                let mut page = d.clone();
                for (k, v) in attrs {
                    page.entry(k).or_insert(v);
                }
                out.push(page);
            }
        }
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    fn rect_of(&self, o: Option<&Obj>) -> Option<Rect> {
        let Some(Obj::Array(a)) = o.map(|o| self.resolve(o)) else {
            return None;
        };
        let v: Vec<f64> = a.iter().filter_map(|o| self.resolve(o).num()).collect();
        let [x0, y0, x1, y1] = v.get(..4)?.try_into().ok()?;
        Some(Rect::new(
            x0.min(x1),
            y0.min(y1),
            (x1 - x0).abs(),
            (y1 - y0).abs(),
        ))
    }

    /// A page box (`PDFDisplayBox`): 0 media, 1 crop, 2 bleed, 3 trim,
    /// 4 art. The others default to the crop box, which defaults to the
    /// media box, and each is clipped to the media box.
    pub fn page_box(&self, index: usize, which: u64) -> Option<Rect> {
        let page = self.pages.get(index)?;
        let media = self
            .rect_of(page.get("MediaBox"))
            .unwrap_or(Rect::new(0.0, 0.0, 612.0, 792.0));
        let crop = self
            .rect_of(page.get("CropBox"))
            .and_then(|c| c.intersection(&media))
            .unwrap_or(media);
        let key = match which {
            0 => return Some(media),
            1 => return Some(crop),
            2 => "BleedBox",
            3 => "TrimBox",
            _ => "ArtBox",
        };
        Some(
            self.rect_of(page.get(key))
                .and_then(|r| r.intersection(&media))
                .unwrap_or(crop),
        )
    }

    /// Draws a page's content into `sink`, in the page's own space.
    pub(crate) fn draw_page(&self, index: usize, sink: &mut dyn Sink) {
        let Some(page) = self.pages.get(index) else {
            return;
        };
        let resources = self
            .get(page, "Resources")
            .and_then(Obj::dict)
            .cloned()
            .unwrap_or_default();
        let mut content = Vec::new();
        match self.get(page, "Contents") {
            Some(Obj::Stream(d, data)) => content = decode(d, data).unwrap_or_default(),
            Some(Obj::Array(parts)) => {
                for p in parts {
                    if let Obj::Stream(d, data) = self.resolve(p) {
                        content.extend(decode(d, data).unwrap_or_default());
                        content.push(b'\n');
                    }
                }
            }
            _ => {}
        }
        let mut run = Interp {
            doc: self,
            sink,
            state: State::default(),
            stack: Vec::new(),
            depth: 0,
        };
        run.run(&content, &resources);
    }
}

/// The number before `n g` ending just before `at` (an `obj` keyword).
fn header_before(s: &[u8], at: usize) -> Option<(u32, u32)> {
    let mut j = at;
    let mut nums = Vec::new();
    for _ in 0..2 {
        while j > 0 && is_white(s[j - 1]) {
            j -= 1;
        }
        let end = j;
        while j > 0 && s[j - 1].is_ascii_digit() {
            j -= 1;
        }
        if j == end {
            return None;
        }
        nums.push(std::str::from_utf8(&s[j..end]).ok()?.parse::<u32>().ok()?);
    }
    if j > 0 && !is_white(s[j - 1]) && !is_delim(s[j - 1]) {
        return None;
    }
    Some((nums[1], nums[0]))
}

/// Where a page is drawn. Paths are in the page's user space and the
/// sink applies the transforms it was given.
pub(crate) trait Sink {
    fn save(&mut self);
    fn restore(&mut self);
    fn concat(&mut self, t: Affine);
    fn fill(&mut self, path: Vec<PathEl>, color: Color, even_odd: bool);
    fn stroke(&mut self, path: Vec<PathEl>, color: Color, width: f64);
    fn clip(&mut self, path: Vec<PathEl>, even_odd: bool);
}

#[derive(Clone)]
struct State {
    fill: Color,
    stroke: Color,
    fill_space: Space,
    stroke_space: Space,
    fill_alpha: f64,
    stroke_alpha: f64,
    line_width: f64,
}

impl Default for State {
    fn default() -> Self {
        State {
            fill: Color::rgba(0.0, 0.0, 0.0, 1.0),
            stroke: Color::rgba(0.0, 0.0, 0.0, 1.0),
            fill_space: Space::Gray,
            stroke_space: Space::Gray,
            fill_alpha: 1.0,
            stroke_alpha: 1.0,
            line_width: 1.0,
        }
    }
}

/// A colour space, by how many components it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Space {
    Gray,
    Rgb,
    Cmyk,
    /// Patterns, separations and others not drawn: fills are skipped.
    Other(usize),
}

fn color_of(space: Space, c: &[f64]) -> Option<Color> {
    let g = |i: usize| c.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0);
    match space {
        Space::Gray => Some(Color::rgba(g(0), g(0), g(0), 1.0)),
        Space::Rgb => Some(Color::rgba(g(0), g(1), g(2), 1.0)),
        Space::Cmyk => {
            let k = g(3);
            Some(Color::rgba(
                (1.0 - g(0)) * (1.0 - k),
                (1.0 - g(1)) * (1.0 - k),
                (1.0 - g(2)) * (1.0 - k),
                1.0,
            ))
        }
        Space::Other(_) => None,
    }
}

struct Interp<'a> {
    doc: &'a Document,
    sink: &'a mut dyn Sink,
    state: State,
    stack: Vec<State>,
    depth: u32,
}

impl Interp<'_> {
    /// A colour space named in a `cs`/`CS` operator.
    fn space(&self, name: &str, resources: &Dict) -> Space {
        let named = |n: &str| match n {
            "DeviceGray" | "G" | "CalGray" => Some(Space::Gray),
            "DeviceRGB" | "RGB" | "CalRGB" => Some(Space::Rgb),
            "DeviceCMYK" | "CMYK" => Some(Space::Cmyk),
            "Pattern" => Some(Space::Other(0)),
            _ => None,
        };
        if let Some(s) = named(name) {
            return s;
        }
        let Some(spaces) = self.doc.get(resources, "ColorSpace").and_then(Obj::dict) else {
            return Space::Other(1);
        };
        let Some(def) = self.doc.get(spaces, name) else {
            return Space::Other(1);
        };
        self.space_of(def)
    }

    fn space_of(&self, def: &Obj) -> Space {
        match self.doc.resolve(def) {
            Obj::Name(n) => match n.as_str() {
                "DeviceGray" | "CalGray" => Space::Gray,
                "DeviceRGB" | "CalRGB" => Space::Rgb,
                "DeviceCMYK" => Space::Cmyk,
                _ => Space::Other(1),
            },
            Obj::Array(a) => match a.first().and_then(Obj::name) {
                // An ICC profile's /N components, or its /Alternate.
                Some("ICCBased") => {
                    let d = a.get(1).map(|o| self.doc.resolve(o)).and_then(Obj::dict);
                    match d.and_then(|d| d.get("N")).and_then(Obj::num) {
                        Some(1.0) => Space::Gray,
                        Some(3.0) => Space::Rgb,
                        Some(4.0) => Space::Cmyk,
                        _ => d
                            .and_then(|d| d.get("Alternate"))
                            .map_or(Space::Rgb, |alt| self.space_of(alt)),
                    }
                }
                Some("CalGray") => Space::Gray,
                Some("CalRGB") | Some("Lab") => Space::Rgb,
                _ => Space::Other(1),
            },
            _ => Space::Other(1),
        }
    }

    fn run(&mut self, content: &[u8], resources: &Dict) {
        let mut l = Lexer::new(content, 0);
        let mut operands: Vec<Obj> = Vec::new();
        let mut path: Vec<PathEl> = Vec::new();
        let mut current = Point { x: 0.0, y: 0.0 };
        let mut pending_clip: Option<bool> = None;
        while let Some(t) = l.token() {
            let op = match t {
                Tok::Word(w) => w,
                t => {
                    if let Some(o) = l.object(t) {
                        operands.push(o);
                    }
                    continue;
                }
            };
            let n: Vec<f64> = operands.iter().filter_map(Obj::num).collect();
            let at = |i: usize| n.get(i).copied().unwrap_or(0.0);
            let pt = |i: usize| Point {
                x: at(i),
                y: at(i + 1),
            };
            match op.as_str() {
                "q" => {
                    self.stack.push(self.state.clone());
                    self.sink.save();
                }
                "Q" => {
                    if let Some(s) = self.stack.pop() {
                        self.state = s;
                        self.sink.restore();
                    }
                }
                "cm" if n.len() >= 6 => {
                    self.sink
                        .concat(Affine([at(0), at(1), at(2), at(3), at(4), at(5)]));
                }
                "w" => self.state.line_width = at(0),
                "m" => {
                    current = pt(0);
                    path.push(PathEl::MoveTo(current));
                }
                "l" => {
                    current = pt(0);
                    path.push(PathEl::LineTo(current));
                }
                "c" => {
                    let (a, b) = (pt(0), pt(2));
                    current = pt(4);
                    path.push(PathEl::CubicTo(a, b, current));
                }
                "v" => {
                    let (a, b) = (current, pt(0));
                    current = pt(2);
                    path.push(PathEl::CubicTo(a, b, current));
                }
                "y" => {
                    let a = pt(0);
                    current = pt(2);
                    path.push(PathEl::CubicTo(a, current, current));
                }
                "h" => path.push(PathEl::Close),
                "re" => {
                    let (x, y, w, h) = (at(0), at(1), at(2), at(3));
                    path.extend([
                        PathEl::MoveTo(Point { x, y }),
                        PathEl::LineTo(Point { x: x + w, y }),
                        PathEl::LineTo(Point { x: x + w, y: y + h }),
                        PathEl::LineTo(Point { x, y: y + h }),
                        PathEl::Close,
                    ]);
                    current = Point { x, y };
                }
                "W" => pending_clip = Some(false),
                "W*" => pending_clip = Some(true),
                "f" | "F" | "f*" | "S" | "s" | "B" | "B*" | "b" | "b*" | "n" => {
                    let mut p = std::mem::take(&mut path);
                    if matches!(op.as_str(), "s" | "b" | "b*") {
                        p.push(PathEl::Close);
                    }
                    let fill = matches!(op.as_str(), "f" | "F" | "f*" | "B" | "B*" | "b" | "b*");
                    let stroke = matches!(op.as_str(), "S" | "s" | "B" | "B*" | "b" | "b*");
                    let even_odd = op.ends_with('*');
                    if fill {
                        self.fill(p.clone(), even_odd);
                    }
                    if stroke && !matches!(self.state.stroke_space, Space::Other(_)) {
                        let c = self.state.stroke.with_alpha_scaled(self.state.stroke_alpha);
                        self.sink.stroke(p.clone(), c, self.state.line_width);
                    }
                    // The clip takes effect after the path is painted.
                    if let Some(eo) = pending_clip.take() {
                        self.sink.clip(p, eo);
                    }
                }
                "g" | "G" | "rg" | "RG" | "k" | "K" => {
                    let space = match op.to_ascii_lowercase().as_str() {
                        "g" => Space::Gray,
                        "rg" => Space::Rgb,
                        _ => Space::Cmyk,
                    };
                    let c = color_of(space, &n).unwrap_or(self.state.fill);
                    if op.chars().all(|ch| ch.is_ascii_lowercase()) {
                        self.state.fill_space = space;
                        self.state.fill = c;
                    } else {
                        self.state.stroke_space = space;
                        self.state.stroke = c;
                    }
                }
                "cs" | "CS" => {
                    let name = operands.last().and_then(Obj::name).unwrap_or("");
                    let space = self.space(name, resources);
                    // Setting a space resets the colour to its initial one.
                    let initial = color_of(space, &[0.0, 0.0, 0.0, 1.0]).unwrap_or(self.state.fill);
                    if op == "cs" {
                        self.state.fill_space = space;
                        self.state.fill = initial;
                    } else {
                        self.state.stroke_space = space;
                        self.state.stroke = initial;
                    }
                }
                "sc" | "scn" => {
                    if let Some(c) = color_of(self.state.fill_space, &n) {
                        self.state.fill = c;
                    }
                }
                "SC" | "SCN" => {
                    if let Some(c) = color_of(self.state.stroke_space, &n) {
                        self.state.stroke = c;
                    }
                }
                "gs" => {
                    let name = operands.last().and_then(Obj::name).unwrap_or("");
                    let gs = self
                        .doc
                        .get(resources, "ExtGState")
                        .and_then(Obj::dict)
                        .and_then(|d| self.doc.get(d, name))
                        .and_then(Obj::dict);
                    if let Some(gs) = gs {
                        if let Some(a) = gs.get("ca").and_then(Obj::num) {
                            self.state.fill_alpha = a;
                        }
                        if let Some(a) = gs.get("CA").and_then(Obj::num) {
                            self.state.stroke_alpha = a;
                        }
                        if let Some(w) = gs.get("LW").and_then(Obj::num) {
                            self.state.line_width = w;
                        }
                    }
                }
                "Do" => {
                    let name = operands
                        .last()
                        .and_then(Obj::name)
                        .unwrap_or("")
                        .to_string();
                    self.xobject(&name, resources);
                }
                "BI" => {
                    // An inline image: skip to its `EI`.
                    while let Some(t) = l.token() {
                        if t == Tok::Word("ID".into()) {
                            break;
                        }
                    }
                    if let Some(e) = find(content, b"EI", l.i) {
                        l.i = e + 2;
                    }
                }
                _ => {}
            }
            operands.clear();
        }
    }

    fn fill(&mut self, p: Vec<PathEl>, even_odd: bool) {
        if matches!(self.state.fill_space, Space::Other(_)) {
            return;
        }
        let c = self.state.fill.with_alpha_scaled(self.state.fill_alpha);
        self.sink.fill(p, c, even_odd);
    }

    /// Draws a form XObject (§8.10): its matrix, clipped to its bounding
    /// box, with its own resources (or the page's).
    fn xobject(&mut self, name: &str, resources: &Dict) {
        if self.depth > 16 {
            return;
        }
        let Some(Obj::Stream(d, data)) = self
            .doc
            .get(resources, "XObject")
            .and_then(Obj::dict)
            .and_then(|x| self.doc.get(x, name))
        else {
            return;
        };
        if d.get("Subtype").and_then(Obj::name) != Some("Form") {
            return;
        }
        let Some(content) = decode(d, data) else {
            return;
        };
        let own = self.doc.get(d, "Resources").and_then(Obj::dict).cloned();
        let res = own.unwrap_or_else(|| resources.clone());
        self.stack.push(self.state.clone());
        self.sink.save();
        if let Some(Obj::Array(m)) = self.doc.get(d, "Matrix") {
            let v: Vec<f64> = m.iter().filter_map(|o| self.doc.resolve(o).num()).collect();
            if let Ok([a, b, c, dd, e, f]) = <[f64; 6]>::try_from(&v[..v.len().min(6)]) {
                self.sink.concat(Affine([a, b, c, dd, e, f]));
            }
        }
        if let Some(r) = self.doc.rect_of(d.get("BBox")) {
            let (x, y, w, h) = (r.x, r.y, r.width, r.height);
            self.sink.clip(
                vec![
                    PathEl::MoveTo(Point { x, y }),
                    PathEl::LineTo(Point { x: x + w, y }),
                    PathEl::LineTo(Point { x: x + w, y: y + h }),
                    PathEl::LineTo(Point { x, y: y + h }),
                    PathEl::Close,
                ],
                false,
            );
        }
        self.depth += 1;
        self.run(&content, &res);
        self.depth -= 1;
        if let Some(s) = self.stack.pop() {
            self.state = s;
        }
        self.sink.restore();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[derive(Default)]
    struct Log(Vec<String>);

    impl Sink for Log {
        fn save(&mut self) {
            self.0.push("save".into());
        }
        fn restore(&mut self) {
            self.0.push("restore".into());
        }
        fn concat(&mut self, t: Affine) {
            self.0.push(format!("concat {:?}", t.0));
        }
        fn fill(&mut self, path: Vec<PathEl>, c: Color, even_odd: bool) {
            self.0.push(format!(
                "fill {} {:.2} {:.2} {:.2} {:.2} eo={even_odd}",
                path.len(),
                c.r,
                c.g,
                c.b,
                c.a
            ));
        }
        fn stroke(&mut self, path: Vec<PathEl>, c: Color, width: f64) {
            self.0
                .push(format!("stroke {} {:.2} w={width}", path.len(), c.r));
        }
        fn clip(&mut self, path: Vec<PathEl>, even_odd: bool) {
            self.0.push(format!("clip {} eo={even_odd}", path.len()));
        }
    }

    fn zlib(b: &[u8]) -> Vec<u8> {
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(b).unwrap();
        z.finish().unwrap()
    }

    /// A one-page PDF whose objects 3 and up sit in an object stream, as
    /// Figma writes them, with Flate content and a form XObject.
    fn sample() -> Vec<u8> {
        let content =
            b"q 0.5 0 0 0.5 0 0 cm /CS0 cs 1 0.5 0 scn /GS0 gs 0 0 m 10 0 l 10 10 l h f* \
                        0 0 1 RG 2 w 0 0 m 4 4 l S Q /Fm0 Do";
        let form = b"0 g 0 0 4 4 re W n 1 1 2 2 re f";
        let pages = "<</Type/Pages/Kids[4 0 R]/Count 1>>";
        let page = "<</Type/Page/Parent 3 0 R/MediaBox[0 0 16 16]/Contents 5 0 R\
                    /Resources<</ColorSpace<</CS0[/ICCBased 6 0 R]>>/ExtGState<</GS0<</ca 0.5>>>>\
                    /XObject<</Fm0 7 0 R>>>>>>";
        let header = format!("3 0 4 {} ", pages.len() + 1);
        let header = header.as_bytes();
        let mut objstm = header.to_vec();
        objstm.extend_from_slice(format!("{pages} {page}").as_bytes());
        let objstm_z = zlib(&objstm);
        let content_z = zlib(content);
        let mut pdf = b"%PDF-1.7\n".to_vec();
        pdf.extend_from_slice(b"1 0 obj <</Type/Catalog/Pages 3 0 R>> endobj\n");
        pdf.extend_from_slice(
            format!(
                "2 0 obj <</Type/ObjStm/N 2/First {}/Filter/FlateDecode/Length {}>>\nstream\n",
                header.len(),
                objstm_z.len()
            )
            .as_bytes(),
        );
        pdf.extend_from_slice(&objstm_z);
        pdf.extend_from_slice(b"\nendstream endobj\n");
        pdf.extend_from_slice(
            format!(
                "5 0 obj <</Filter/FlateDecode/Length {}>>\nstream\n",
                content_z.len()
            )
            .as_bytes(),
        );
        pdf.extend_from_slice(&content_z);
        pdf.extend_from_slice(b"\nendstream endobj\n");
        pdf.extend_from_slice(b"6 0 obj <</N 3/Length 0>>\nstream\n\nendstream endobj\n");
        pdf.extend_from_slice(
            format!(
                "7 0 obj <</Type/XObject/Subtype/Form/BBox[0 0 8 8]/Matrix[1 0 0 1 4 4]/Length {}>>\nstream\n",
                form.len()
            )
            .as_bytes(),
        );
        pdf.extend_from_slice(form);
        pdf.extend_from_slice(b"\nendstream endobj\n%%EOF\n");
        pdf
    }

    #[test]
    fn draws_a_page_with_object_streams_and_forms() {
        let doc = Document::parse(&sample()).unwrap();
        assert_eq!(doc.page_count(), 1);
        assert_eq!(doc.page_box(0, 0), Some(Rect::new(0.0, 0.0, 16.0, 16.0)));
        let mut log = Log::default();
        doc.draw_page(0, &mut log);
        assert_eq!(
            log.0,
            [
                "save",
                "concat [0.5, 0.0, 0.0, 0.5, 0.0, 0.0]",
                "fill 4 1.00 0.50 0.00 0.50 eo=true",
                "stroke 2 0.00 w=2",
                "restore",
                "save",
                "concat [1.0, 0.0, 0.0, 1.0, 4.0, 4.0]",
                "clip 5 eo=false",
                "clip 5 eo=false",
                "fill 5 0.00 0.00 0.00 1.00 eo=false",
                "restore",
            ]
        );
    }

    #[test]
    fn reads_strings_names_and_references() {
        let s = b"<</A (a\\(b\\)\\101) /B <48 49> /C [1 0 R -2.5 /N#20x] /D true>>";
        let mut l = Lexer::new(s, 0);
        let t = l.token().unwrap();
        let Some(Obj::Dict(d)) = l.object(t) else {
            panic!()
        };
        assert_eq!(d["A"], Obj::Str(b"a(b)A".to_vec()));
        assert_eq!(d["B"], Obj::Str(b"HI".to_vec()));
        assert_eq!(
            d["C"],
            Obj::Array(vec![Obj::Ref(1), Obj::Num(-2.5), Obj::Name("N x".into())])
        );
        assert_eq!(d["D"], Obj::Bool(true));
        assert!(Document::parse(b"not a pdf").is_none());
    }
}
