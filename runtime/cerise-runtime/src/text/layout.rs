//! Paragraph layout for attributed text, the way TextKit 1 lays out a text
//! container: paragraphs split at newlines, lines break at word boundaries
//! (or between characters when a word doesn't fit), and paragraph styles
//! set alignment, indents, line heights and spacing.
//!
//! Glyph indices are UTF-16 indices: every code unit has one glyph slot,
//! and the second half of a surrogate pair has an empty glyph.

use crate::graphics::{Color, Rect};

use super::{font, line_metrics, Face};

/// `NSTextAlignment`.
pub mod align {
    pub const LEFT: i64 = 0;
    pub const CENTER: i64 = 1;
    pub const RIGHT: i64 = 2;
    pub const JUSTIFIED: i64 = 3;
    pub const NATURAL: i64 = 4;
}

/// `NSLineBreakMode`.
pub mod brk {
    pub const WORD_WRAP: i64 = 0;
    pub const CHAR_WRAP: i64 = 1;
    pub const CLIP: i64 = 2;
    pub const TRUNCATE_HEAD: i64 = 3;
    pub const TRUNCATE_TAIL: i64 = 4;
    pub const TRUNCATE_MIDDLE: i64 = 5;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParaStyle {
    pub alignment: i64,
    pub line_break_mode: i64,
    pub line_spacing: f64,
    pub paragraph_spacing: f64,
    pub paragraph_spacing_before: f64,
    pub min_line_height: f64,
    pub max_line_height: f64,
    pub line_height_multiple: f64,
    pub first_line_head_indent: f64,
    pub head_indent: f64,
    /// Positive: from the leading margin; negative or zero: from the
    /// trailing margin.
    pub tail_indent: f64,
}

impl Default for ParaStyle {
    fn default() -> Self {
        ParaStyle {
            alignment: align::NATURAL,
            line_break_mode: brk::WORD_WRAP,
            line_spacing: 0.0,
            paragraph_spacing: 0.0,
            paragraph_spacing_before: 0.0,
            min_line_height: 0.0,
            max_line_height: 0.0,
            line_height_multiple: 0.0,
            first_line_head_indent: 0.0,
            head_indent: 0.0,
            tail_indent: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharStyle {
    pub face: Face,
    pub size: f64,
    pub color: Color,
    pub kern: f64,
    pub baseline_offset: f64,
    pub underline: bool,
    pub strikethrough: bool,
    pub background: Option<Color>,
    pub para: ParaStyle,
}

/// A run of text in one style: UTF-16 indices `start..end`.
#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub style: CharStyle,
}

#[derive(Debug, Clone, Copy)]
pub struct Container {
    /// 0 or very large means unbounded.
    pub width: f64,
    pub height: f64,
    pub padding: f64,
    /// 0 means no limit.
    pub max_lines: usize,
    pub line_break_mode: i64,
}

/// A glyph in a line, positioned in container coordinates on the line's
/// baseline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LaidGlyph {
    /// The UTF-16 index, or `usize::MAX` for an inserted ellipsis.
    pub index: usize,
    pub id: u16,
    pub x: f64,
    pub advance: f64,
    /// Index into the layout's spans.
    pub span: usize,
    /// False for glyphs that take no ink: line ends and the second half of
    /// surrogate pairs.
    pub visible: bool,
    /// The face it is drawn in: its span's, or a fallback.
    pub face: Face,
}

#[derive(Debug, Clone)]
pub struct LineFragment {
    /// The whole fragment: the container's width, the line's height plus
    /// spacing.
    pub rect: Rect,
    /// The part the text covers.
    pub used: Rect,
    /// The baseline's y in container coordinates.
    pub baseline: f64,
    /// The characters (and glyphs) in this line: `start..end`.
    pub range: (usize, usize),
    pub glyphs: Vec<LaidGlyph>,
    /// Characters hidden by truncation, if this line was truncated.
    pub truncated: Option<(usize, usize)>,
}

#[derive(Debug, Clone, Default)]
pub struct Layout {
    pub spans: Vec<Span>,
    pub lines: Vec<LineFragment>,
    /// The union of the lines' used rectangles.
    pub used: Rect,
    /// Characters not laid out (past the line limit or the height).
    pub laid_out_end: usize,
}

const UNBOUNDED: f64 = 1e7;

fn is_space(c: u16) -> bool {
    matches!(c, 0x20 | 0x09 | 0xa0 | 0x3000)
}

fn is_newline(c: u16) -> bool {
    matches!(c, 0x0a | 0x0d | 0x2028 | 0x2029)
}

struct Metrics {
    ascent: f64,
    descent: f64,
    leading: f64,
}

fn metrics(s: &CharStyle) -> Metrics {
    let m = line_metrics(s.face, s.size);
    Metrics {
        ascent: m.ascent,
        descent: m.descent,
        leading: (m.line_height - m.ascent - m.descent).max(0.0),
    }
}

/// Per UTF-16 unit: glyph id, advance, whether it inks, and the face it
/// is drawn in (the span's, or a fallback for a character it lacks).
fn shape(text: &[u16], spans: &[Span], span_of: &[usize]) -> Vec<(u16, f64, bool, Face)> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    let mut prev: Option<(u16, usize, Face)> = None;
    while i < text.len() {
        let st = &spans[span_of[i]].style;
        let px = st.size as f32;
        let (c, units) = match char::decode_utf16(text[i..].iter().copied()).next() {
            Some(Ok(c)) => (c, c.len_utf16()),
            _ => ('\u{fffd}', 1),
        };
        if is_newline(text[i]) {
            out.push((0, 0.0, false, st.face));
            prev = None;
            i += 1;
            continue;
        }
        let face = super::face_for_char(st.face, c);
        let f = font(face);
        let id = f.lookup_glyph_index(c);
        let adv = super::advance(face, st.size, id) + st.kern;
        if let Some((p, ps, pf)) = prev {
            if ps == span_of[i] && pf == face {
                if let Some(k) = f.horizontal_kern_indexed(p, id, px) {
                    // Kerning between a pair adjusts the first glyph's advance.
                    if let Some(last) = out.last_mut() {
                        last.1 += k as f64;
                    }
                }
            }
        }
        out.push((id, adv, !c.is_whitespace(), face));
        for _ in 1..units {
            out.push((0, 0.0, false, face));
        }
        prev = Some((id, span_of[i], face));
        i += units;
    }
    out
}

/// Where lines break inside `start..end` (a paragraph without its line
/// end), as `(line_start, line_end)` with trailing spaces included in the
/// line they follow.
fn break_lines(
    text: &[u16],
    shaped: &[(u16, f64, bool, Face)],
    start: usize,
    end: usize,
    first_width: f64,
    width: f64,
    mode: i64,
) -> Vec<(usize, usize)> {
    let mut lines = Vec::new();
    let mut line_start = start;
    let mut x = 0.0;
    let mut last_break: Option<usize> = None;
    let mut i = start;
    let single = matches!(
        mode,
        brk::CLIP | brk::TRUNCATE_HEAD | brk::TRUNCATE_TAIL | brk::TRUNCATE_MIDDLE
    );
    while i < end {
        let avail = if lines.is_empty() { first_width } else { width };
        let adv = shaped[i].1;
        if !single && x + adv > avail + 1e-6 && i > line_start && !is_space(text[i]) {
            let cut = match last_break {
                Some(b) if b > line_start && mode != brk::CHAR_WRAP => b,
                _ => i,
            };
            lines.push((line_start, cut));
            line_start = cut;
            last_break = None;
            x = shaped[cut..i].iter().map(|g| g.1).sum();
        }
        x += adv;
        let after_space = is_space(text[i]) || text[i] == u16::from(b'-');
        if after_space || (i + 1 < end && cjk_break_between(text[i], text[i + 1])) {
            last_break = Some(i + 1);
        }
        i += 1;
    }
    lines.push((line_start, end));
    if !single && mode != brk::CHAR_WRAP {
        push_out_orphan(text, shaped, &mut lines, width);
    }
    lines
}

/// Whether a line may break between two UTF-16 units, as between Chinese,
/// Japanese and Korean characters.
fn cjk_break_between(a: u16, b: u16) -> bool {
    match (char::from_u32(a as u32), char::from_u32(b as u32)) {
        (Some(a), Some(b)) => super::may_break_between(a, b),
        _ => false,
    }
}

/// Moves the word before a paragraph's last line down when that line
/// holds a single word, like UIKit's standard line break strategy, which
/// "pushes out individual lines to avoid an orphan word on the last line
/// of the paragraph" (NSParagraphStyle.LineBreakStrategy.pushOut).
fn push_out_orphan(
    text: &[u16],
    shaped: &[(u16, f64, bool, Face)],
    lines: &mut [(usize, usize)],
    width: f64,
) {
    let n = lines.len();
    if n < 2 {
        return;
    }
    let (a, b) = lines[n - 1];
    let mut e = b;
    while e > a && is_space(text[e - 1]) {
        e -= 1;
    }
    if e == a || text[a..e].iter().any(|&c| is_space(c)) {
        return;
    }
    let (pa, pb) = lines[n - 2];
    // The previous line ends with its trailing space; its last word starts
    // after the space before that.
    let mut w = pb;
    while w > pa && is_space(text[w - 1]) {
        w -= 1;
    }
    let Some(cut) = (pa..w).rev().find(|&i| is_space(text[i])).map(|i| i + 1) else {
        return;
    };
    if cut <= pa || ink_width(text, shaped, cut, b) > width + 1e-6 {
        return;
    }
    lines[n - 2] = (pa, cut);
    lines[n - 1] = (cut, b);
}

/// Width of `a..b` without trailing spaces.
fn ink_width(text: &[u16], shaped: &[(u16, f64, bool, Face)], a: usize, b: usize) -> f64 {
    let mut e = b;
    while e > a && (is_space(text[e - 1]) || is_newline(text[e - 1])) {
        e -= 1;
    }
    shaped[a..e].iter().map(|g| g.1).sum()
}

/// Lays `text` out in a container.
pub fn layout(text: &[u16], spans: Vec<Span>, c: &Container, uses_leading: bool) -> Layout {
    let n = text.len();
    let mut span_of = vec![0usize; n];
    for (k, s) in spans.iter().enumerate() {
        for slot in span_of.iter_mut().take(s.end.min(n)).skip(s.start) {
            *slot = k;
        }
    }
    let mut out = Layout {
        spans,
        ..Layout::default()
    };
    if n == 0 || out.spans.is_empty() {
        return out;
    }
    let shaped = shape(text, &out.spans, &span_of);
    let width = if c.width <= 0.0 || c.width >= UNBOUNDED {
        UNBOUNDED
    } else {
        c.width
    };
    let max_height = if c.height <= 0.0 || c.height >= UNBOUNDED {
        f64::INFINITY
    } else {
        c.height
    };
    let mut y = 0.0;
    let mut used_bottom: f64 = 0.0;
    let mut p = 0;
    let mut done = false;
    let mut first_paragraph = true;
    while p < n && !done {
        // The paragraph is p..pe, followed by its line end (if any).
        let mut pe = p;
        while pe < n && !is_newline(text[pe]) {
            pe += 1;
        }
        let next = if pe < n {
            // CR LF counts as one line end.
            if text[pe] == 0x0d && pe + 1 < n && text[pe + 1] == 0x0a {
                pe + 2
            } else {
                pe + 1
            }
        } else {
            pe
        };
        let para = out.spans[span_of[p.min(n - 1)]].style.para;
        if !first_paragraph {
            y += para.paragraph_spacing_before;
        }
        let left = c.padding;
        let right = width - c.padding;
        let tail = if para.tail_indent > 0.0 {
            left + para.tail_indent
        } else {
            right + para.tail_indent
        };
        let first_x = left + para.first_line_head_indent;
        let rest_x = left + para.head_indent;
        let mode = para.line_break_mode;
        let lines = break_lines(
            text,
            &shaped,
            p,
            pe,
            (tail - first_x).max(0.0),
            (tail - rest_x).max(0.0),
            mode,
        );
        for (li, &(a, b)) in lines.iter().enumerate() {
            let last_in_paragraph = li + 1 == lines.len();
            let line_end = if last_in_paragraph { next } else { b };
            let at_limit = c.max_lines > 0 && out.lines.len() + 1 == c.max_lines;
            let more_after = !(last_in_paragraph && next >= n);
            // Line metrics: the tallest font on the line.
            let mut asc: f64 = 0.0;
            let mut desc: f64 = 0.0;
            let mut lead: f64 = 0.0;
            let range_for_metrics = if a < b { a..b } else { a..(a + 1).min(n) };
            for i in range_for_metrics {
                let mt = metrics(&out.spans[span_of[i]].style);
                asc = asc.max(mt.ascent);
                desc = desc.max(mt.descent);
                lead = lead.max(mt.leading);
            }
            let natural = asc + desc + if uses_leading { lead } else { 0.0 };
            let mut h = natural;
            if para.line_height_multiple > 0.0 {
                h *= para.line_height_multiple;
            }
            if para.min_line_height > 0.0 {
                h = h.max(para.min_line_height);
            }
            if para.max_line_height > 0.0 {
                h = h.min(para.max_line_height);
            }
            if !out.lines.is_empty() && y + h > max_height + 1e-6 {
                done = true;
                break;
            }
            // Glyphs sit at the bottom of a line taller than its text.
            let baseline = y + h
                - desc
                - if uses_leading && h <= natural {
                    lead
                } else {
                    0.0
                };
            let x0 = if li == 0 { first_x } else { rest_x };
            let avail = (tail - x0).max(0.0);
            let mut glyphs = Vec::new();
            let mut x = 0.0;
            for i in a..line_end {
                let (id, adv, visible, face) = shaped[i];
                glyphs.push(LaidGlyph {
                    index: i,
                    id,
                    x,
                    advance: adv,
                    span: span_of[i],
                    visible,
                    face,
                });
                x += adv;
            }
            let mut line_width = ink_width(text, &shaped, a, b);
            let mut truncated = None;
            let truncate_mode = if at_limit && more_after {
                Some(c.line_break_mode)
            } else if matches!(
                mode,
                brk::TRUNCATE_HEAD | brk::TRUNCATE_TAIL | brk::TRUNCATE_MIDDLE
            ) && line_width > avail + 1e-6
            {
                Some(mode)
            } else {
                None
            };
            // Head and middle truncation are drawn as tail truncation for
            // now; wrapping and clipping modes just cut the text off.
            if let Some(brk::TRUNCATE_HEAD | brk::TRUNCATE_TAIL | brk::TRUNCATE_MIDDLE) =
                truncate_mode
            {
                truncated = truncate_tail(&mut glyphs, &out.spans, avail, line_end);
                line_width = glyphs.last().map_or(0.0, |g| g.x + g.advance);
            }
            let offset = match para.alignment {
                align::CENTER => ((avail - line_width) / 2.0).max(0.0),
                align::RIGHT => (avail - line_width).max(0.0),
                _ => 0.0,
            };
            for g in &mut glyphs {
                g.x += x0 + offset;
            }
            let mut frag_h = h;
            if !(last_in_paragraph && next >= n) {
                frag_h += para.line_spacing;
            }
            let used = Rect::new(x0 + offset, y, line_width, h);
            used_bottom = used_bottom.max(y + h);
            out.lines.push(LineFragment {
                rect: Rect::new(0.0, y, width.min(UNBOUNDED), frag_h),
                used,
                baseline,
                range: (a, line_end),
                glyphs,
                truncated,
            });
            out.laid_out_end = line_end;
            y += frag_h;
            if at_limit {
                done = true;
                break;
            }
        }
        if !done {
            y += para.paragraph_spacing;
        }
        first_paragraph = false;
        p = next;
    }
    let x0 = out
        .lines
        .iter()
        .map(|l| l.used.x)
        .fold(f64::INFINITY, f64::min);
    let x1 = out
        .lines
        .iter()
        .map(|l| l.used.max_x())
        .fold(f64::NEG_INFINITY, f64::max);
    if !out.lines.is_empty() {
        out.used = Rect::new(x0, 0.0, (x1 - x0).max(0.0), used_bottom);
    }
    out
}

/// Cuts the line's glyphs so they and an ellipsis fit in `avail`, and
/// appends the ellipsis. Returns the hidden character range.
fn truncate_tail(
    glyphs: &mut Vec<LaidGlyph>,
    spans: &[Span],
    avail: f64,
    line_end: usize,
) -> Option<(usize, usize)> {
    let last = glyphs
        .iter()
        .rev()
        .find(|g| g.visible)
        .or(glyphs.last())
        .copied()?;
    let st = &spans[last.span].style;
    let f = font(st.face);
    let id = f.lookup_glyph_index('\u{2026}');
    let ell = f.metrics_indexed(id, st.size as f32).advance_width as f64;
    let mut keep = glyphs.len();
    while keep > 0 {
        let g = &glyphs[keep - 1];
        let w = g.x + g.advance;
        let trailing_space = !g.visible;
        if w + ell <= avail + 1e-6 && !trailing_space {
            break;
        }
        keep -= 1;
    }
    let hidden_start = glyphs.get(keep).map_or(line_end, |g| g.index);
    let x = glyphs
        .get(keep.wrapping_sub(1))
        .map_or(0.0, |g| g.x + g.advance);
    glyphs.truncate(keep);
    glyphs.push(LaidGlyph {
        index: usize::MAX,
        id,
        x,
        advance: ell,
        span: last.span,
        visible: true,
        face: st.face,
    });
    Some((hidden_start, line_end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style() -> CharStyle {
        CharStyle {
            face: Face::REGULAR,
            size: 17.0,
            color: Color::rgba(0.0, 0.0, 0.0, 1.0),
            kern: 0.0,
            baseline_offset: 0.0,
            underline: false,
            strikethrough: false,
            background: None,
            para: ParaStyle::default(),
        }
    }

    fn run(text: &str, width: f64, max_lines: usize, para: ParaStyle) -> Layout {
        let t: Vec<u16> = text.encode_utf16().collect();
        let mut st = style();
        st.para = para;
        let spans = vec![Span {
            start: 0,
            end: t.len(),
            style: st,
        }];
        layout(
            &t,
            spans,
            &Container {
                width,
                height: 0.0,
                padding: 0.0,
                max_lines,
                line_break_mode: brk::TRUNCATE_TAIL,
            },
            true,
        )
    }

    #[test]
    fn short_text_is_one_line() {
        let l = run("Hello", 0.0, 0, ParaStyle::default());
        assert_eq!(l.lines.len(), 1);
        assert!(l.used.width > 30.0 && l.used.width < 60.0, "{:?}", l.used);
        assert!(l.used.height > 18.0 && l.used.height < 24.0, "{:?}", l.used);
    }

    #[test]
    fn words_wrap_and_newlines_start_paragraphs() {
        let l = run("one two three four five six", 80.0, 0, ParaStyle::default());
        assert!(l.lines.len() >= 3, "{}", l.lines.len());
        for line in &l.lines {
            assert!(line.used.width <= 80.0 + 1e-6);
        }
        let l = run("a\nb", 0.0, 0, ParaStyle::default());
        assert_eq!(l.lines.len(), 2);
        assert_eq!(l.lines[0].range, (0, 2));
        assert_eq!(l.lines[1].range, (2, 3));
    }

    #[test]
    fn line_limits_truncate_with_an_ellipsis() {
        let l = run("one two three four five six", 80.0, 1, ParaStyle::default());
        assert_eq!(l.lines.len(), 1);
        let line = &l.lines[0];
        assert!(line.truncated.is_some());
        assert_eq!(line.glyphs.last().unwrap().index, usize::MAX);
        assert!(line.used.width <= 80.0 + 1e-6, "{:?}", line.used);
    }

    #[test]
    fn fixed_line_heights_and_centring() {
        let para = ParaStyle {
            min_line_height: 30.0,
            max_line_height: 30.0,
            alignment: align::CENTER,
            ..ParaStyle::default()
        };
        let l = run("Hi", 100.0, 0, para);
        assert!((l.used.height - 30.0).abs() < 1e-9);
        let line = &l.lines[0];
        assert!((line.used.x - (100.0 - line.used.width) / 2.0).abs() < 1e-9);
        // The glyphs sit at the bottom of the taller line.
        assert!(line.baseline > 20.0);
    }
}
