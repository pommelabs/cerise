//! TextKit 1: NSTextStorage, NSLayoutManager and NSTextContainer, laid out
//! by [`crate::text::layout`], plus the string drawing and measuring
//! methods on NSString and NSAttributedString.
//!
//! Glyph indices are character (UTF-16) indices. Layout is computed when
//! asked for and cached until the text, its attributes or the container
//! change.

use std::sync::Arc;

use cerise_abi::{HostFn, Machine, Result};

use super::{point_arg, rect_arg, ret, ret_f, ret_point, ret_rect, ret_size, size_arg, style};
use crate::coregraphics::context as cgx;
use crate::foundation::attributed::{self, AttrData};
use crate::foundation::{self, collections, props, string_value};
use crate::graphics::{Color, Glyph, Point, Rect, Size};
use crate::mem;
use crate::objc::{self, Class, Id, Payload};
use crate::text::layout::{self as tl, CharStyle, Container, Layout, ParaStyle, Span};
use crate::text::{self, Face};

const NOT_FOUND: u64 = i64::MAX as u64;
/// Text containers this big or bigger don't limit layout.
const UNBOUNDED: f64 = 1e7;

// ---- Attributes to styles -----------------------------------------------------

fn number(obj: Id) -> f64 {
    foundation::value::number_value(obj)
        .map(|n| n.as_f64())
        .unwrap_or(0.0)
}

fn para_style(ps: Id) -> ParaStyle {
    if ps == 0 {
        return ParaStyle::default();
    }
    let f = |k| props::get_f64(ps, k);
    ParaStyle {
        alignment: props::get(ps, "alignment") as i64,
        line_break_mode: props::get(ps, "lineBreakMode") as i64,
        line_spacing: f("lineSpacing"),
        paragraph_spacing: f("paragraphSpacing"),
        paragraph_spacing_before: f("paragraphSpacingBefore"),
        min_line_height: f("minimumLineHeight"),
        max_line_height: f("maximumLineHeight"),
        line_height_multiple: f("lineHeightMultiple"),
        first_line_head_indent: f("firstLineHeadIndent"),
        head_indent: f("headIndent"),
        tail_indent: f("tailIndent"),
    }
}

/// The style an attributes dictionary gives. Text without a font is
/// Helvetica 12 on iOS; the system face stands in for it.
pub fn char_style(attrs: Id) -> CharStyle {
    let mut s = CharStyle {
        face: Face::REGULAR,
        size: 12.0,
        color: Color::rgba(0.0, 0.0, 0.0, 1.0),
        kern: 0.0,
        baseline_offset: 0.0,
        underline: false,
        strikethrough: false,
        background: None,
        para: ParaStyle::default(),
    };
    if attrs == 0 {
        return s;
    }
    for (k, v) in collections::entries(attrs) {
        let Some(key) = string_value(k) else {
            continue;
        };
        match key.as_str() {
            "NSFont" => {
                if let Some((face, size)) = style::font_value(v) {
                    s.face = face;
                    s.size = size;
                }
            }
            "NSColor" => {
                if let Some(c) = style::any_color_value(v) {
                    s.color = c;
                }
            }
            "NSBackgroundColor" => s.background = style::any_color_value(v),
            "NSKern" => s.kern = number(v),
            "NSBaselineOffset" => s.baseline_offset = number(v),
            "NSUnderline" => s.underline = number(v) != 0.0,
            "NSStrikethrough" => s.strikethrough = number(v) != 0.0,
            "NSParagraphStyle" => s.para = para_style(v),
            _ => {}
        }
    }
    s
}

/// The styled runs of an attributed string.
pub fn spans_of(d: &AttrData) -> Vec<Span> {
    d.spans()
        .into_iter()
        .map(|(start, end, attrs)| Span {
            start,
            end,
            style: char_style(attrs),
        })
        .collect()
}

// ---- Drawing laid-out text --------------------------------------------------------

/// Which glyphs of a line fall in `start..end`.
fn in_range(index: usize, start: usize, end: usize) -> bool {
    index == usize::MAX || (index >= start && index < end)
}

/// Draws the backgrounds of `start..end` with the container's origin at
/// `origin`.
fn draw_backgrounds(ctx: Id, lay: &Layout, start: usize, end: usize, origin: Point) {
    cgx::with(ctx, |d| {
        for line in &lay.lines {
            for g in &line.glyphs {
                let Some(bg) = lay.spans.get(g.span).and_then(|s| s.style.background) else {
                    continue;
                };
                if !in_range(g.index, start, end) {
                    continue;
                }
                let r = Rect::new(
                    origin.x + g.x,
                    origin.y + line.rect.y,
                    g.advance,
                    line.rect.height,
                );
                d.fill_rect_with(r, bg);
            }
        }
    });
}

/// Draws the glyphs of `start..end`, with underlines and strikethroughs,
/// with the container's origin at `origin`.
fn draw_glyphs(ctx: Id, lay: &Layout, start: usize, end: usize, origin: Point) {
    cgx::with(ctx, |d| {
        for line in &lay.lines {
            // Consecutive glyphs of one span and face make one text run.
            let mut run: Vec<Glyph> = Vec::new();
            let mut run_key = (usize::MAX, None);
            let mut decorations: Vec<(usize, f64, f64)> = Vec::new();
            let flush = |d: &mut cgx::ContextData,
                         run: &mut Vec<Glyph>,
                         key: (usize, Option<text::Face>)| {
                if run.is_empty() {
                    return;
                }
                if let (Some(s), Some(face)) = (lay.spans.get(key.0), key.1) {
                    d.show_glyphs(face, s.style.size, s.style.color, run);
                }
                run.clear();
            };
            for g in &line.glyphs {
                if !g.visible || !in_range(g.index, start, end) {
                    continue;
                }
                let key = (g.span, Some(g.face));
                if key != run_key {
                    flush(d, &mut run, run_key);
                    run_key = key;
                }
                let style = lay.spans.get(g.span).map(|s| s.style);
                let offset = style.map(|s| s.baseline_offset).unwrap_or(0.0);
                run.push(Glyph {
                    id: g.id,
                    x: origin.x + g.x,
                    y: origin.y + line.baseline - offset,
                });
                if style.is_some_and(|s| s.underline || s.strikethrough) {
                    decorations.push((g.span, g.x, g.advance));
                }
            }
            flush(d, &mut run, run_key);
            for (span, x, w) in decorations {
                let s = lay.spans[span].style;
                let thick = (s.size / 14.0).max(0.5);
                let m = text::line_metrics(s.face, s.size);
                let base = origin.y + line.baseline - s.baseline_offset;
                if s.underline {
                    let r = Rect::new(origin.x + x, base + m.descent * 0.4, w, thick);
                    d.fill_rect_with(r, s.color);
                }
                if s.strikethrough {
                    let r = Rect::new(origin.x + x, base - m.ascent * 0.35, w, thick);
                    d.fill_rect_with(r, s.color);
                }
            }
        }
    });
}

// ---- NSTextContainer --------------------------------------------------------------

fn container_params(tc: Id) -> Container {
    Container {
        width: props::get_f64(tc, "_w"),
        height: props::get_f64(tc, "_h"),
        padding: props::get_f64(tc, "lineFragmentPadding"),
        max_lines: props::get(tc, "maximumNumberOfLines") as usize,
        line_break_mode: props::get(tc, "lineBreakMode") as i64,
    }
}

fn set_container_size(tc: Id, s: Size) {
    props::set_raw(tc, "_w", s.width.to_bits());
    props::set_raw(tc, "_h", s.height.to_bits());
}

fn setup_container(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let cls = define_class("NSTextContainer", Some(nsobject), true);
    props::doubles(cls, &[("lineFragmentPadding", 5.0)]);
    props::scalars(
        cls,
        &[
            ("maximumNumberOfLines", 0),
            ("lineBreakMode", 0),
            ("widthTracksTextView", 0),
            ("heightTracksTextView", 0),
        ],
    );
    props::objects(cls, &["exclusionPaths"]);
    for (sel, f) in [
        (
            "init",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                set_container_size(
                    obj,
                    Size {
                        width: UNBOUNDED,
                        height: UNBOUNDED,
                    },
                );
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithSize:", |m| {
            let (obj, s) = (m.x(0), size_arg(m, 0));
            set_container_size(obj, s);
            ret(m, obj)
        }),
        ("size", |m| {
            let obj = m.x(0);
            let s = Size {
                width: props::get_f64(obj, "_w"),
                height: props::get_f64(obj, "_h"),
            };
            ret_size(m, s)
        }),
        ("setSize:", |m| {
            let (obj, s) = (m.x(0), size_arg(m, 0));
            set_container_size(obj, s);
            Ok(())
        }),
        ("layoutManager", |m| {
            let v = props::get(m.x(0), "_layoutManager");
            ret(m, v)
        }),
        ("setLayoutManager:", |m| {
            props::set_raw(m.x(0), "_layoutManager", m.x(2));
            Ok(())
        }),
        ("isSimpleRectangularTextContainer", |m| ret(m, 1)),
        ("textLayoutManager", |m| ret(m, 0)),
    ] {
        im(cls, sel, f);
    }
    im(cls, "exclusionPaths", |m| {
        let v = props::get(m.x(0), "exclusionPaths");
        let v = if v == 0 { foundation::empty_array() } else { v };
        ret(m, v)
    });
}

// ---- NSLayoutManager --------------------------------------------------------------

type Key = (Vec<u16>, Vec<(usize, Id)>, [u64; 5], bool);

#[derive(Default)]
struct LmData {
    /// Retained.
    containers: Vec<Id>,
    /// The text storage; unretained, as it owns the layout manager.
    storage: Id,
    uses_font_leading: bool,
    cache: Option<(Key, Arc<Layout>)>,
}

impl Payload for LmData {
    fn references(&self) -> Vec<Id> {
        self.containers.clone()
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

fn lm<R>(obj: Id, f: impl FnOnce(&mut LmData) -> R) -> R {
    objc::payload(obj, f)
}

/// The layout of `obj`'s text in its first container.
fn layout_of(obj: Id) -> (Arc<Layout>, Id) {
    let (storage, tc, leading) = lm(obj, |d| {
        (
            d.storage,
            d.containers.first().copied().unwrap_or(0),
            d.uses_font_leading,
        )
    });
    let data = attributed::data(storage).unwrap_or_default();
    let c = container_params(tc);
    let key: Key = (
        data.text.clone(),
        data.runs.clone(),
        [
            c.width.to_bits(),
            c.height.to_bits(),
            c.padding.to_bits(),
            c.max_lines as u64,
            c.line_break_mode as u64,
        ],
        leading,
    );
    if let Some(hit) = lm(obj, |d| {
        d.cache
            .as_ref()
            .filter(|(k, _)| *k == key)
            .map(|(_, l)| l.clone())
    }) {
        return (hit, tc);
    }
    let lay = Arc::new(tl::layout(&data.text, spans_of(&data), &c, leading));
    lm(obj, |d| d.cache = Some((key, lay.clone())));
    (lay, tc)
}

fn range_arg(m: &dyn Machine, first: usize) -> (usize, usize) {
    let (loc, len) = (m.x(first) as usize, m.x(first + 1) as usize);
    (loc, loc.saturating_add(len))
}

fn ret_range(m: &mut dyn Machine, start: usize, end: usize) -> Result<()> {
    m.set_x(0, start as u64);
    m.set_x(1, end.saturating_sub(start) as u64);
    Ok(())
}

fn write_range(ptr: u64, start: usize, end: usize) {
    if ptr != 0 {
        // SAFETY: an `NSRangePointer`.
        unsafe {
            mem::write(ptr, start as u64);
            mem::write(ptr + 8, end.saturating_sub(start) as u64);
        }
    }
}

fn union(a: Option<Rect>, b: Rect) -> Rect {
    match a {
        None => b,
        Some(a) => {
            let x = a.x.min(b.x);
            let y = a.y.min(b.y);
            Rect::new(
                x,
                y,
                a.max_x().max(b.max_x()) - x,
                a.max_y().max(b.max_y()) - y,
            )
        }
    }
}

/// Per line, the rectangle enclosing the glyphs of `start..end`.
fn enclosing_rects(lay: &Layout, start: usize, end: usize) -> Vec<Rect> {
    let mut out = Vec::new();
    for line in &lay.lines {
        let (ls, le) = line.range;
        if le <= start || ls >= end {
            // An empty range at a line's start still has a caret rect.
            if !(start == end && start == ls) {
                continue;
            }
        }
        let mut x0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY;
        for g in &line.glyphs {
            if g.index >= start && g.index < end.max(start + 1) && g.index != usize::MAX {
                x0 = x0.min(g.x);
                x1 = x1.max(g.x + g.advance);
            }
        }
        if x0 > x1 {
            x0 = line.used.x;
            x1 = line.used.x;
        }
        out.push(Rect::new(x0, line.rect.y, x1 - x0, line.rect.height));
    }
    out
}

/// The line holding glyph `i` (or the last line).
fn line_of(lay: &Layout, i: usize) -> Option<&tl::LineFragment> {
    lay.lines
        .iter()
        .find(|l| i >= l.range.0 && i < l.range.1)
        .or(lay.lines.last())
}

/// The character nearest to a point, and how far across it the point is.
fn index_at(lay: &Layout, p: Point) -> (usize, f64) {
    let Some(line) = lay
        .lines
        .iter()
        .find(|l| p.y < l.rect.max_y())
        .or(lay.lines.last())
    else {
        return (0, 0.0);
    };
    let glyphs: Vec<_> = line
        .glyphs
        .iter()
        .filter(|g| g.index != usize::MAX)
        .collect();
    for g in &glyphs {
        if p.x < g.x + g.advance {
            let f = if g.advance > 0.0 {
                ((p.x - g.x) / g.advance).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return (g.index, f);
        }
    }
    match glyphs.last() {
        Some(g) => (g.index, 1.0),
        None => (line.range.0, 0.0),
    }
}

fn write_f(ptr: u64, v: f64) {
    if ptr != 0 {
        // SAFETY: a `CGFloat *`.
        unsafe { mem::write(ptr, v) };
    }
}

fn setup_layout_manager(nsobject: Class) {
    use objc::{add_method as im, define_class};
    let cls = define_class("NSLayoutManager", Some(nsobject), true);
    props::objects(cls, &["delegate"]);
    props::scalars(
        cls,
        &[
            ("allowsNonContiguousLayout", 0),
            ("showsInvisibleCharacters", 0),
            ("showsControlCharacters", 0),
            ("limitsLayoutForSuspiciousContents", 0),
            ("usesDefaultHyphenation", 0),
        ],
    );
    for (sel, f) in [
        ("textStorage", (|m: &mut dyn Machine| {
            let v = lm(m.x(0), |d| d.storage);
            ret(m, v)
        }) as HostFn),
        ("setTextStorage:", |m| {
            let v = m.x(2);
            lm(m.x(0), |d| d.storage = v);
            Ok(())
        }),
        ("textContainers", |m| {
            let v = lm(m.x(0), |d| d.containers.clone());
            ret(m, collections::array(&v))
        }),
        ("addTextContainer:", |m| {
            let (obj, tc) = (m.x(0), m.x(2));
            if tc != 0 {
                lm(obj, |d| d.containers.push(objc::retain(tc)));
                props::set_raw(tc, "_layoutManager", obj);
            }
            Ok(())
        }),
        ("insertTextContainer:atIndex:", |m| {
            let (obj, tc, i) = (m.x(0), m.x(2), m.x(3) as usize);
            if tc != 0 {
                lm(obj, |d| {
                    let i = i.min(d.containers.len());
                    d.containers.insert(i, objc::retain(tc))
                });
                props::set_raw(tc, "_layoutManager", obj);
            }
            Ok(())
        }),
        ("removeTextContainerAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let tc = lm(obj, |d| (i < d.containers.len()).then(|| d.containers.remove(i)));
            match tc {
                Some(tc) => {
                    props::set_raw(tc, "_layoutManager", 0);
                    objc::release(m, tc)
                }
                None => Ok(()),
            }
        }),
        ("usesFontLeading", |m| {
            let v = lm(m.x(0), |d| d.uses_font_leading);
            ret(m, v as u64)
        }),
        ("setUsesFontLeading:", |m| {
            let v = super::bool_arg(m, 2);
            lm(m.x(0), |d| d.uses_font_leading = v);
            Ok(())
        }),
        ("numberOfGlyphs", |m| {
            let s = lm(m.x(0), |d| d.storage);
            let n = attributed::data(s).map(|d| d.text.len()).unwrap_or(0);
            ret(m, n as u64)
        }),
        ("glyphAtIndex:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let i = m.x(2) as usize;
            let id = lay
                .lines
                .iter()
                .flat_map(|l| &l.glyphs)
                .find(|g| g.index == i)
                .map(|g| g.id)
                .unwrap_or(0);
            ret(m, id as u64)
        }),
        ("isValidGlyphIndex:", |m| {
            let s = lm(m.x(0), |d| d.storage);
            let n = attributed::data(s).map(|d| d.text.len()).unwrap_or(0);
            let v = (m.x(2) as usize) < n;
            ret(m, v as u64)
        }),
        ("ensureLayoutForTextContainer:", |m| {
            layout_of(m.x(0));
            Ok(())
        }),
        ("ensureLayoutForGlyphRange:", |m| {
            layout_of(m.x(0));
            Ok(())
        }),
        ("ensureLayoutForCharacterRange:", |m| {
            layout_of(m.x(0));
            Ok(())
        }),
        ("ensureGlyphsForCharacterRange:", |_| Ok(())),
        ("ensureGlyphsForGlyphRange:", |_| Ok(())),
        (
            "invalidateLayoutForCharacterRange:actualCharacterRange:",
            |m| {
                write_range(m.x(4), m.x(2) as usize, (m.x(2) + m.x(3)) as usize);
                Ok(())
            },
        ),
        ("invalidateDisplayForCharacterRange:", |_| Ok(())),
        ("invalidateDisplayForGlyphRange:", |_| Ok(())),
        (
            "invalidateGlyphsForCharacterRange:changeInLength:actualCharacterRange:",
            |_| Ok(()),
        ),
        ("textContainerChangedGeometry:", |_| Ok(())),
        (
            "processEditingForTextStorage:edited:range:changeInLength:invalidatedRange:",
            |_| Ok(()),
        ),
        ("glyphRangeForTextContainer:", |m| {
            let (lay, _) = layout_of(m.x(0));
            ret_range(m, 0, lay.laid_out_end)
        }),
        ("glyphRangeForCharacterRange:actualCharacterRange:", |m| {
            let (s, e) = range_arg(m, 2);
            write_range(m.x(4), s, e);
            ret_range(m, s, e)
        }),
        ("characterRangeForGlyphRange:actualGlyphRange:", |m| {
            let (s, e) = range_arg(m, 2);
            write_range(m.x(4), s, e);
            ret_range(m, s, e)
        }),
        ("glyphRangeForBoundingRect:inTextContainer:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let r = rect_arg(m, 0);
            let lines: Vec<_> = lay
                .lines
                .iter()
                .filter(|l| l.rect.max_y() > r.y && l.rect.y < r.max_y())
                .collect();
            match (lines.first(), lines.last()) {
                (Some(a), Some(b)) => ret_range(m, a.range.0, b.range.1),
                _ => ret_range(m, 0, 0),
            }
        }),
        ("usedRectForTextContainer:", |m| {
            let (lay, _) = layout_of(m.x(0));
            ret_rect(m, lay.used)
        }),
        ("textContainerForGlyphAtIndex:effectiveRange:", |m| {
            let (lay, tc) = layout_of(m.x(0));
            write_range(m.x(3), 0, lay.laid_out_end);
            ret(m, tc)
        }),
        ("boundingRectForGlyphRange:inTextContainer:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let (s, e) = range_arg(m, 2);
            let r = enclosing_rects(&lay, s, e)
                .into_iter()
                .fold(None, |acc, r| Some(union(acc, r)))
                .unwrap_or_default();
            ret_rect(m, r)
        }),
        (
            "enumerateEnclosingRectsForGlyphRange:withinSelectedGlyphRange:inTextContainer:usingBlock:",
            |m| {
                let (lay, _) = layout_of(m.x(0));
                let (s, e) = range_arg(m, 2);
                let block = m.x(7);
                let stop = mem::leak(8);
                for r in enclosing_rects(&lay, s, e) {
                    crate::blocks::invoke_f(m, block, &[stop], &[r.x, r.y, r.width, r.height])?;
                    // SAFETY: the BOOL the block may set.
                    if unsafe { mem::read::<u8>(stop) } != 0 {
                        break;
                    }
                }
                Ok(())
            },
        ),
        ("enumerateLineFragmentsForGlyphRange:usingBlock:", |m| {
            let (lay, tc) = layout_of(m.x(0));
            let (s, e) = range_arg(m, 2);
            let block = m.x(4);
            let stop = mem::leak(8);
            for l in &lay.lines {
                if l.range.1 <= s || l.range.0 >= e {
                    continue;
                }
                let (r, u) = (l.rect, l.used);
                crate::blocks::invoke_f(
                    m,
                    block,
                    &[tc, l.range.0 as u64, (l.range.1 - l.range.0) as u64, stop],
                    &[r.x, r.y, r.width, r.height, u.x, u.y, u.width, u.height],
                )?;
                // SAFETY: as above.
                if unsafe { mem::read::<u8>(stop) } != 0 {
                    break;
                }
            }
            Ok(())
        }),
        ("lineFragmentRectForGlyphAtIndex:effectiveRange:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let i = m.x(2) as usize;
            let (r, range) = line_of(&lay, i)
                .map(|l| (l.rect, l.range))
                .unwrap_or_default();
            write_range(m.x(3), range.0, range.1);
            ret_rect(m, r)
        }),
        ("lineFragmentRectForGlyphAtIndex:effectiveRange:withoutAdditionalLayout:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let i = m.x(2) as usize;
            let (r, range) = line_of(&lay, i)
                .map(|l| (l.rect, l.range))
                .unwrap_or_default();
            write_range(m.x(3), range.0, range.1);
            ret_rect(m, r)
        }),
        ("lineFragmentUsedRectForGlyphAtIndex:effectiveRange:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let i = m.x(2) as usize;
            let (r, range) = line_of(&lay, i)
                .map(|l| (l.used, l.range))
                .unwrap_or_default();
            write_range(m.x(3), range.0, range.1);
            ret_rect(m, r)
        }),
        ("locationForGlyphAtIndex:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let i = m.x(2) as usize;
            let p = line_of(&lay, i)
                .map(|l| {
                    let x = l
                        .glyphs
                        .iter()
                        .find(|g| g.index == i)
                        .map(|g| g.x)
                        .unwrap_or(l.used.max_x());
                    Point {
                        x: x - l.rect.x,
                        y: l.baseline - l.rect.y,
                    }
                })
                .unwrap_or_default();
            ret_point(m, p)
        }),
        ("truncatedGlyphRangeInLineFragmentForGlyphAtIndex:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let i = m.x(2) as usize;
            match line_of(&lay, i).and_then(|l| l.truncated) {
                Some((s, e)) => ret_range(m, s, e),
                None => {
                    m.set_x(0, NOT_FOUND);
                    m.set_x(1, 0);
                    Ok(())
                }
            }
        }),
        (
            "characterIndexForPoint:inTextContainer:fractionOfDistanceBetweenInsertionPoints:",
            |m| {
                let (lay, _) = layout_of(m.x(0));
                let (i, f) = index_at(&lay, point_arg(m, 0));
                write_f(m.x(3), f);
                ret(m, i as u64)
            },
        ),
        ("glyphIndexForPoint:inTextContainer:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let (i, _) = index_at(&lay, point_arg(m, 0));
            ret(m, i as u64)
        }),
        (
            "glyphIndexForPoint:inTextContainer:fractionOfDistanceThroughGlyph:",
            |m| {
                let (lay, _) = layout_of(m.x(0));
                let (i, f) = index_at(&lay, point_arg(m, 0));
                write_f(m.x(3), f);
                ret(m, i as u64)
            },
        ),
        ("extraLineFragmentRect", |m| ret_rect(m, Rect::default())),
        ("extraLineFragmentUsedRect", |m| ret_rect(m, Rect::default())),
        ("extraLineFragmentTextContainer", |m| ret(m, 0)),
        ("drawBackgroundForGlyphRange:atPoint:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let (s, e) = range_arg(m, 2);
            draw_backgrounds(cgx::current(), &lay, s, e, point_arg(m, 0));
            Ok(())
        }),
        ("drawGlyphsForGlyphRange:atPoint:", |m| {
            let (lay, _) = layout_of(m.x(0));
            let (s, e) = range_arg(m, 2);
            draw_glyphs(cgx::current(), &lay, s, e, point_arg(m, 0));
            Ok(())
        }),
        ("defaultLineHeightForFont:", |m| {
            let (face, size) = style::font_value(m.x(2)).unwrap_or((Face::REGULAR, 12.0));
            ret_f(m, text::line_metrics(face, size).line_height.ceil())
        }),
        ("defaultBaselineOffsetForFont:", |m| {
            let (face, size) = style::font_value(m.x(2)).unwrap_or((Face::REGULAR, 12.0));
            ret_f(m, text::line_metrics(face, size).ascent)
        }),
    ] {
        im(cls, sel, f);
    }
}

// ---- NSTextStorage ----------------------------------------------------------------

fn layout_managers(obj: Id) -> Vec<Id> {
    let arr = props::get(obj, "_layoutManagers");
    if arr == 0 {
        Vec::new()
    } else {
        collections::items(arr)
    }
}

fn set_layout_managers(m: &mut dyn Machine, obj: Id, v: &[Id]) -> Result<()> {
    let arr = collections::array(v);
    props::set_object(m, obj, "_layoutManagers", arr)
}

fn setup_storage() {
    use objc::{add_method as im, define_class};
    let Some(mutable) = objc::class_named("NSMutableAttributedString") else {
        return;
    };
    let cls = define_class("NSTextStorage", Some(mutable), true);
    props::objects(cls, &["delegate"]);
    for (sel, f) in [
        (
            "layoutManagers",
            (|m: &mut dyn Machine| {
                let v = layout_managers(m.x(0));
                ret(m, collections::array(&v))
            }) as HostFn,
        ),
        ("addLayoutManager:", |m| {
            let (obj, l) = (m.x(0), m.x(2));
            if l == 0 {
                return Ok(());
            }
            let mut v = layout_managers(obj);
            v.push(l);
            set_layout_managers(m, obj, &v)?;
            lm(l, |d| d.storage = obj);
            Ok(())
        }),
        ("removeLayoutManager:", |m| {
            let (obj, l) = (m.x(0), m.x(2));
            let mut v = layout_managers(obj);
            v.retain(|&x| x != l);
            if l != 0 {
                lm(l, |d| d.storage = 0);
            }
            set_layout_managers(m, obj, &v)
        }),
        ("editedMask", |m| ret(m, 0)),
        ("editedRange", |m| {
            m.set_x(0, NOT_FOUND);
            m.set_x(1, 0);
            Ok(())
        }),
        ("changeInLength", |m| ret(m, 0)),
        ("edited:range:changeInLength:", |_| Ok(())),
        ("processEditing", |_| Ok(())),
        ("fixesAttributesLazily", |m| ret(m, 0)),
        ("ensureAttributesAreFixedInRange:", |_| Ok(())),
        ("invalidateAttributesInRange:", |_| Ok(())),
    ] {
        im(cls, sel, f);
    }
}

// ---- String drawing ----------------------------------------------------------------

/// `NSStringDrawingUsesLineFragmentOrigin`.
const USES_LINE_FRAGMENT_ORIGIN: u64 = 1;

/// Lays out `d` for string drawing: no padding, the given size, and one
/// line unless the line fragment origin option asks for more.
fn layout_string(d: &AttrData, size: Size, options: u64) -> Layout {
    let multi = options & USES_LINE_FRAGMENT_ORIGIN != 0;
    let c = Container {
        width: if multi && size.width > 0.0 {
            size.width
        } else {
            UNBOUNDED
        },
        height: if multi && size.height > 0.0 {
            size.height
        } else {
            UNBOUNDED
        },
        padding: 0.0,
        max_lines: if multi { 0 } else { 1 },
        line_break_mode: if multi {
            tl::brk::WORD_WRAP
        } else {
            tl::brk::CLIP
        },
    };
    tl::layout(&d.text, spans_of(d), &c, false)
}

/// The rect `boundingRectWithSize:` reports: from the origin, or above
/// the baseline for single-line measuring.
fn bounding(lay: &Layout, options: u64) -> Rect {
    let u = lay.used;
    let w = u.max_x().max(0.0);
    let h = u.max_y().max(0.0);
    if options & USES_LINE_FRAGMENT_ORIGIN != 0 {
        Rect::new(0.0, 0.0, w, h)
    } else {
        let ascent = lay.lines.first().map(|l| l.baseline).unwrap_or(0.0);
        Rect::new(0.0, -ascent, w, h)
    }
}

fn attr_data_for_string(s: Id, attrs: Id) -> AttrData {
    let text: Vec<u16> = string_value(s).unwrap_or_default().encode_utf16().collect();
    AttrData {
        runs: vec![(text.len(), attrs)],
        text,
    }
}

fn draw_in_rect(d: &AttrData, r: Rect, options: u64) {
    let lay = layout_string(
        d,
        Size {
            width: r.width,
            height: r.height,
        },
        options,
    );
    let ctx = cgx::current();
    let origin = Point { x: r.x, y: r.y };
    let n = d.text.len();
    draw_backgrounds(ctx, &lay, 0, n, origin);
    draw_glyphs(ctx, &lay, 0, n, origin);
}

fn setup_string_drawing() {
    use objc::add_method as im;
    if let Some(cls) = objc::class_named("NSAttributedString") {
        for (sel, f) in [
            (
                "size",
                (|m: &mut dyn Machine| {
                    let d = attributed::data(m.x(0)).unwrap_or_default();
                    let b = bounding(
                        &layout_string(&d, Size::default(), 0),
                        USES_LINE_FRAGMENT_ORIGIN,
                    );
                    ret_size(
                        m,
                        Size {
                            width: b.width,
                            height: b.height,
                        },
                    )
                }) as HostFn,
            ),
            ("boundingRectWithSize:options:context:", |m| {
                let (d, s, o) = (
                    attributed::data(m.x(0)).unwrap_or_default(),
                    size_arg(m, 0),
                    m.x(2),
                );
                ret_rect(m, bounding(&layout_string(&d, s, o), o))
            }),
            ("drawAtPoint:", |m| {
                let (d, p) = (
                    attributed::data(m.x(0)).unwrap_or_default(),
                    point_arg(m, 0),
                );
                draw_in_rect(&d, Rect::new(p.x, p.y, 0.0, 0.0), 0);
                Ok(())
            }),
            ("drawInRect:", |m| {
                let (d, r) = (attributed::data(m.x(0)).unwrap_or_default(), rect_arg(m, 0));
                draw_in_rect(&d, r, USES_LINE_FRAGMENT_ORIGIN);
                Ok(())
            }),
            ("drawWithRect:options:context:", |m| {
                let (d, r, o) = (
                    attributed::data(m.x(0)).unwrap_or_default(),
                    rect_arg(m, 0),
                    m.x(2),
                );
                draw_in_rect(&d, r, o);
                Ok(())
            }),
        ] {
            im(cls, sel, f);
        }
    }
    if let Some(cls) = objc::class_named("NSString") {
        for (sel, f) in [
            (
                "sizeWithAttributes:",
                (|m: &mut dyn Machine| {
                    let d = attr_data_for_string(m.x(0), m.x(2));
                    let b = bounding(
                        &layout_string(&d, Size::default(), 0),
                        USES_LINE_FRAGMENT_ORIGIN,
                    );
                    ret_size(
                        m,
                        Size {
                            width: b.width,
                            height: b.height,
                        },
                    )
                }) as HostFn,
            ),
            ("boundingRectWithSize:options:attributes:context:", |m| {
                let (d, s, o) = (attr_data_for_string(m.x(0), m.x(3)), size_arg(m, 0), m.x(2));
                ret_rect(m, bounding(&layout_string(&d, s, o), o))
            }),
            ("drawAtPoint:withAttributes:", |m| {
                let (d, p) = (attr_data_for_string(m.x(0), m.x(2)), point_arg(m, 0));
                draw_in_rect(&d, Rect::new(p.x, p.y, 0.0, 0.0), 0);
                Ok(())
            }),
            ("drawInRect:withAttributes:", |m| {
                let (d, r) = (attr_data_for_string(m.x(0), m.x(2)), rect_arg(m, 0));
                draw_in_rect(&d, r, USES_LINE_FRAGMENT_ORIGIN);
                Ok(())
            }),
            ("drawWithRect:options:attributes:context:", |m| {
                let (d, r, o) = (attr_data_for_string(m.x(0), m.x(3)), rect_arg(m, 0), m.x(2));
                draw_in_rect(&d, r, o);
                Ok(())
            }),
        ] {
            im(cls, sel, f);
        }
    }
}

pub(crate) fn setup() {
    let nsobject = foundation::nsobject();
    setup_container(nsobject);
    setup_layout_manager(nsobject);
    setup_storage();
    setup_string_drawing();
}
