//! UISegmentedControl: a row of segments, each a title, an image or a
//! `UIAction`, with at most one selected.
//!
//! Sources: Apple's public UISegmentedControl documentation
//! (developer.apple.com/documentation/uikit/uisegmentedcontrol) for the
//! API and its behaviour; sizes and colours are measured from Simulator
//! screenshots.

use cerise_abi::{HostFn, Machine, Result};

use super::{bool_arg, parts, ret, ret_bool, ret_f, ret_size, view};
use crate::foundation::{self, props};
use crate::graphics::{rounded_rect, Color, DrawOp, Rect, Size};
use crate::objc::{self, Id};
use crate::text::{self, Face, Weight};

/// UISegmentedControlNoSegment.
const NO_SEGMENT: u64 = u64::MAX;
/// A segmented control's height.
pub(crate) const HEIGHT: f64 = 32.0;
/// Space either side of a segment's content.
const PADDING: f64 = 12.0;
/// How far the selected segment's pill sits inside the track.
const INSET: f64 = 2.0;
const FONT_SIZE: f64 = 13.0;
/// UIControlStateSelected.
const STATE_SELECTED: u64 = 4;
/// UIControlEventValueChanged.
const VALUE_CHANGED: u64 = 1 << 12;

/// One segment. The control retains its title (a copy), image and action.
#[derive(Clone, Default)]
struct Segment {
    title: Id,
    image: Id,
    action: Id,
    disabled: bool,
    /// A width set with `setWidth:forSegmentAtIndex:`; 0 sizes it
    /// automatically.
    width: f64,
}

crate::process_local! {
    static SEGMENTS: std::sync::Mutex<std::collections::HashMap<Id, Vec<Segment>>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

fn segments(obj: Id) -> Vec<Segment> {
    SEGMENTS.with(|s| s.lock().unwrap().get(&obj).cloned().unwrap_or_default())
}

fn with_segments<R>(obj: Id, f: impl FnOnce(&mut Vec<Segment>) -> R) -> R {
    SEGMENTS.with(|s| f(s.lock().unwrap().entry(obj).or_default()))
}

/// The segments' content changed: sizes that depend on it are stale.
fn changed(obj: Id) {
    super::autolayout::invalidate();
    view::view(obj, |v| v.needs_layout = true);
}

/// Makes a segment from an item of `initWithItems:`, a string or an image.
fn segment_for_item(m: &mut dyn Machine, item: Id) -> Result<Segment> {
    let mut seg = Segment::default();
    if objc::is_kind_of(item, "NSString") {
        seg.title = objc::send(m, item, "copy", &[])?;
    } else if objc::is_kind_of(item, "UIImage") {
        objc::retain(item);
        seg.image = item;
    }
    Ok(seg)
}

/// Makes a segment from a `UIAction`: its title and image.
fn segment_for_action(m: &mut dyn Machine, action: Id) -> Result<Segment> {
    let mut seg = Segment::default();
    if action == 0 {
        return Ok(seg);
    }
    objc::retain(action);
    seg.action = action;
    let title = objc::send(m, action, "title", &[])?;
    if title != 0 && foundation::string_value(title).is_some_and(|t| !t.is_empty()) {
        seg.title = objc::send(m, title, "copy", &[])?;
    }
    let image = objc::send(m, action, "image", &[])?;
    if image != 0 {
        objc::retain(image);
        seg.image = image;
    }
    Ok(seg)
}

fn release_segment(m: &mut dyn Machine, seg: &Segment) -> Result<()> {
    for o in [seg.title, seg.image, seg.action] {
        objc::release(m, o)?;
    }
    Ok(())
}

fn insert(obj: Id, seg: Segment, at: u64) -> Result<()> {
    with_segments(obj, |s| {
        let i = (at as usize).min(s.len());
        s.insert(i, seg);
        // The selection stays on the same segment.
        let sel = props::get(obj, "selectedSegmentIndex");
        if sel != NO_SEGMENT && sel as usize >= i {
            props::set_raw(obj, "selectedSegmentIndex", sel + 1);
        }
    });
    changed(obj);
    Ok(())
}

/// Replaces one part of segment `i`, releasing what it held.
fn replace(m: &mut dyn Machine, obj: Id, i: u64, f: impl FnOnce(&mut Segment) -> Id) -> Result<()> {
    let old = with_segments(obj, |s| s.get_mut(i as usize).map(f));
    changed(obj);
    objc::release(m, old.unwrap_or(0))
}

/// The style a title is drawn in, in `state` (normal or selected): the
/// font and colour from `setTitleTextAttributes:forState:`, or the
/// system's.
fn title_style(obj: Id, selected: bool) -> (Face, f64, Color) {
    let weight = if selected {
        Weight::Semibold
    } else {
        Weight::Regular
    };
    let mut face = Face::system(weight, FONT_SIZE);
    let mut size = FONT_SIZE;
    let mut color = Color::rgba(0.0, 0.0, 0.0, 1.0);
    let normal = props::get(obj, "_normalTitleAttributes");
    let chosen = props::get(obj, "_selectedTitleAttributes");
    // Selected titles fall back to the normal attributes.
    let dicts = if selected {
        vec![normal, chosen]
    } else {
        vec![normal]
    };
    for dict in dicts.into_iter().filter(|&d| d != 0) {
        for (k, v) in foundation::collections::entries(dict) {
            match foundation::string_value(k).as_deref() {
                Some("NSFont") => {
                    if let Some((f, s)) = super::style::font_value(v) {
                        (face, size) = (f, s);
                    }
                }
                Some("NSColor") => {
                    if let Some(c) = super::style::color_value(v) {
                        color = c;
                    }
                }
                _ => {}
            }
        }
    }
    (face, size, color)
}

/// The size of a segment's content: its image and title side by side.
fn content_size(obj: Id, seg: &Segment, selected: bool) -> Size {
    let mut w = 0.0;
    let mut h: f64 = 0.0;
    if seg.image != 0 {
        let s = super::image::image_size(seg.image);
        w += s.width;
        h = h.max(s.height);
    }
    if let Some(t) = foundation::string_value(seg.title).filter(|t| !t.is_empty()) {
        let (face, size, _) = title_style(obj, selected);
        if w > 0.0 {
            w += 4.0;
        }
        w += text::shape_line(face, size, &t).width;
        h = h.max(text::line_metrics(face, size).line_height);
    }
    Size {
        width: w,
        height: h,
    }
}

/// A segment's natural width: the wider of its content, plain or selected,
/// with padding.
fn natural_width(obj: Id, seg: &Segment) -> f64 {
    let w = content_size(obj, seg, false)
        .width
        .max(content_size(obj, seg, true).width);
    w + 2.0 * PADDING
}

/// The control's natural size: equal segments as wide as the widest (or
/// each its own width when it apportions by content), and any fixed widths.
pub(crate) fn intrinsic_size(obj: Id) -> Size {
    let segs = segments(obj);
    let by_content = props::get(obj, "apportionsSegmentWidthsByContent") != 0;
    let widest = segs
        .iter()
        .filter(|s| s.width <= 0.0)
        .map(|s| natural_width(obj, s))
        .fold(0.0, f64::max);
    let width = segs
        .iter()
        .map(|s| {
            if s.width > 0.0 {
                s.width
            } else if by_content {
                natural_width(obj, s)
            } else {
                widest
            }
        })
        .sum::<f64>();
    let content_h = segs
        .iter()
        .map(|s| content_size(obj, s, true).height)
        .fold(0.0, f64::max);
    Size {
        width: width.ceil(),
        height: HEIGHT.max(content_h + 8.0),
    }
}

/// Each segment's left edge and width across `width` points: fixed widths
/// first, then the rest shared equally, or in proportion to content.
fn segment_frames(obj: Id, width: f64) -> Vec<(f64, f64)> {
    let segs = segments(obj);
    let by_content = props::get(obj, "apportionsSegmentWidthsByContent") != 0;
    let fixed: Vec<f64> = segs.iter().map(|s| s.width).collect();
    let naturals: Vec<f64> = segs.iter().map(|s| natural_width(obj, s)).collect();
    split(width, &fixed, &naturals, by_content)
}

/// Shares `width` between segments with these fixed widths (0 for
/// automatic) and natural widths.
fn split(width: f64, fixed: &[f64], naturals: &[f64], by_content: bool) -> Vec<(f64, f64)> {
    let auto: Vec<usize> = (0..fixed.len()).filter(|&i| fixed[i] <= 0.0).collect();
    let left = (width - fixed.iter().map(|w| w.max(0.0)).sum::<f64>()).max(0.0);
    let total_natural: f64 = auto.iter().map(|&i| naturals[i]).sum();
    let mut x = 0.0;
    let mut out = Vec::with_capacity(fixed.len());
    for (i, &f) in fixed.iter().enumerate() {
        let w = if f > 0.0 {
            f
        } else if by_content && total_natural > 0.0 {
            left * naturals[i] / total_natural
        } else {
            left / auto.len().max(1) as f64
        };
        out.push((x, w));
        x += w;
    }
    out
}

/// The segment under `x`, in the control's coordinates.
fn segment_at(obj: Id, x: f64) -> Option<usize> {
    let width = view::view(obj, |v| v.frame.width);
    let frames = segment_frames(obj, width);
    let last = frames.len().checked_sub(1)?;
    Some(
        frames
            .iter()
            .position(|&(sx, w)| x < sx + w)
            .unwrap_or(last),
    )
}

/// A tap at `x` in the control: selects the segment under it (unless it or
/// the control is disabled), performs its action and sends
/// value-changed. A momentary control lets go of the segment after.
pub(crate) fn tapped(m: &mut dyn Machine, obj: Id, x: f64) -> Result<()> {
    let Some(i) = segment_at(obj, x) else {
        return Ok(());
    };
    let segs = segments(obj);
    if segs[i].disabled {
        return Ok(());
    }
    let momentary = props::get(obj, "isMomentary") != 0;
    if !momentary && props::get(obj, "selectedSegmentIndex") == i as u64 {
        return Ok(());
    }
    props::set_raw(obj, "selectedSegmentIndex", i as u64);
    if segs[i].action != 0 {
        super::button::perform(m, segs[i].action, obj)?;
    }
    objc::send(m, obj, "sendActionsForControlEvents:", &[VALUE_CHANGED])?;
    if momentary {
        props::set_raw(obj, "selectedSegmentIndex", NO_SEGMENT);
    }
    Ok(())
}

/// Draws a segmented control: a capsule track, filled with the control's
/// background colour under the system's translucent grey, the selected
/// segment as a raised white capsule. Each segment's image and title are
/// an image view and a label over it (see [`sync_parts`]). On iOS 26 the background colour takes the capsule's
/// shape: Firefox's library panel switcher (`layer4`) shows as a capsule
/// of that colour darkened by the track in the iOS 27.2 Simulator.
pub(crate) fn ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let enabled = props::get(obj, "isEnabled") & 0xff != 0;
    let alpha = if enabled { alpha } else { alpha * 0.4 };
    let radius = rect.height / 2.0;
    if let Some(bg) = super::style::color_value(view::view(obj, |v| v.background)) {
        ops.push(DrawOp::Path {
            path: rounded_rect(rect, [radius; 4]),
            color: bg.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
    ops.push(DrawOp::Path {
        path: rounded_rect(rect, [radius; 4]),
        color: Color::rgba(0.463, 0.463, 0.502, 0.12).with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    let frames = segment_frames(obj, rect.width);
    let selected = props::get(obj, "selectedSegmentIndex");
    if let Some(&(x, w)) = frames.get(selected as usize) {
        let pill = Rect::new(
            rect.x + x + INSET,
            rect.y + INSET,
            (w - 2.0 * INSET).max(0.0),
            (rect.height - 2.0 * INSET).max(0.0),
        );
        let r = pill.height / 2.0;
        ops.push(DrawOp::Shadow {
            path: rounded_rect(pill, [r; 4]),
            color: Color::rgba(0.0, 0.0, 0.0, 0.12 * alpha),
            blur: 2.0,
            clip,
        });
        let tint = super::style::color_value(props::get(obj, "selectedSegmentTintColor"))
            .unwrap_or(Color::rgba(1.0, 1.0, 1.0, 1.0));
        ops.push(DrawOp::Path {
            path: rounded_rect(pill, [r; 4]),
            color: tint.with_alpha_scaled(alpha),
            stroke: None,
            clip,
        });
    }
}

/// Shows each segment's image and title, side by side in the middle of
/// the segment, in an image view and a label.
pub(crate) fn sync_parts(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let enabled = props::get(obj, "isEnabled") & 0xff != 0;
    let share = if enabled { 1.0 } else { 0.4 };
    let (width, height) = view::view(obj, |v| (v.frame.width, v.frame.height));
    let segs = segments(obj);
    let frames = segment_frames(obj, width);
    let selected = props::get(obj, "selectedSegmentIndex");
    for (i, (seg, &(x, w))) in segs.iter().zip(&frames).enumerate() {
        let is_selected = i as u64 == selected;
        let (face, size, mut color) = title_style(obj, is_selected);
        if seg.disabled {
            color = color.with_alpha_scaled(0.3);
        }
        let content = content_size(obj, seg, is_selected);
        let mut cx = x + (w - content.width) / 2.0;
        let image_key = format!("_segmentImage{i}");
        if seg.image != 0 {
            let s = super::image::image_size(seg.image);
            let r = Rect::new(cx, (height - s.height) / 2.0, s.width, s.height);
            parts::image(m, obj, &image_key, seg.image, color, share, r)?;
            cx += s.width + 4.0;
        } else {
            parts::hide(m, obj, &image_key)?;
        }
        let title_key = format!("_segmentTitle{i}");
        match foundation::string_value(seg.title).filter(|t| !t.is_empty()) {
            Some(t) => {
                // A title alone is centred in its segment; beside an image
                // it starts after it.
                let (frame, alignment) = if seg.image != 0 {
                    let r = Rect::new(cx, 0.0, (x + w - cx).max(0.0), height);
                    (r, parts::ALIGN_LEFT)
                } else {
                    (Rect::new(x, 0.0, w, height), parts::ALIGN_CENTER)
                };
                parts::label(
                    m,
                    obj,
                    &title_key,
                    &parts::Text {
                        text: &t,
                        face,
                        size,
                        color: color.with_alpha_scaled(share),
                        alignment,
                        lines: 1,
                        line_spacing: 0.0,
                        frame,
                    },
                )?;
            }
            None => parts::hide(m, obj, &title_key)?,
        }
    }
    // Segments since removed hide their parts.
    for i in segs.len().. {
        let (image_key, title_key) = (format!("_segmentImage{i}"), format!("_segmentTitle{i}"));
        if props::get(obj, &image_key) == 0 && props::get(obj, &title_key) == 0 {
            break;
        }
        parts::hide(m, obj, &image_key)?;
        parts::hide(m, obj, &title_key)?;
    }
    Ok(())
}

fn init_with_items(m: &mut dyn Machine) -> Result<()> {
    let (obj, items) = (m.x(0), m.x(2));
    let obj = objc::send_f(m, obj, "initWithFrame:", &[], &[0.0, 0.0, 0.0, HEIGHT])?;
    let mut segs = Vec::new();
    for item in foundation::collections::items(items) {
        segs.push(segment_for_item(m, item)?);
    }
    with_segments(obj, |s| *s = segs);
    let size = intrinsic_size(obj);
    view::set_frame(m, obj, Rect::new(0.0, 0.0, size.width, size.height))?;
    ret(m, obj)
}

fn init_with_actions(m: &mut dyn Machine) -> Result<()> {
    let (obj, actions) = (m.x(0), m.x(2));
    let frame = super::rect_arg(m, 0);
    let obj = objc::send_f(
        m,
        obj,
        "initWithFrame:",
        &[],
        &[frame.x, frame.y, frame.width, frame.height],
    )?;
    let mut segs = Vec::new();
    for action in foundation::collections::items(actions) {
        segs.push(segment_for_action(m, action)?);
    }
    with_segments(obj, |s| *s = segs);
    ret(m, obj)
}

fn set_title_attributes(m: &mut dyn Machine) -> Result<()> {
    let (obj, attrs, state) = (m.x(0), m.x(2), m.x(3));
    let name = if state & STATE_SELECTED != 0 {
        "_selectedTitleAttributes"
    } else {
        "_normalTitleAttributes"
    };
    let copy = if attrs != 0 {
        objc::send(m, attrs, "copy", &[])?
    } else {
        0
    };
    props::set_object(m, obj, name, copy)?;
    objc::release(m, copy)?;
    changed(obj);
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let control = objc::class_named("UIControl").expect("UIControl first");
    let cls = define_class("UISegmentedControl", Some(control), true);
    props::scalars(
        cls,
        &[
            ("selectedSegmentIndex", NO_SEGMENT),
            ("isMomentary", 0),
            ("apportionsSegmentWidthsByContent", 0),
            ("isSpringLoaded", 0),
            // UISegmentedControlStylePlain, long deprecated.
            ("segmentedControlStyle", 0),
        ],
    );
    props::objects(
        cls,
        &[
            "selectedSegmentTintColor",
            "_normalTitleAttributes",
            "_selectedTitleAttributes",
        ],
    );
    for (sel, f) in [
        ("initWithItems:", init_with_items as HostFn),
        ("initWithFrame:actions:", init_with_actions),
        ("numberOfSegments", |m| {
            let n = segments(m.x(0)).len();
            ret(m, n as u64)
        }),
        ("setSelectedSegmentIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2));
            let n = segments(obj).len() as u64;
            let v = if (i as i64) < 0 || i >= n {
                NO_SEGMENT
            } else {
                i
            };
            props::set_raw(obj, "selectedSegmentIndex", v);
            Ok(())
        }),
        ("setMomentary:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isMomentary", v);
            Ok(())
        }),
        ("setApportionsSegmentWidthsByContent:", |m| {
            let (obj, v) = (m.x(0), bool_arg(m, 2));
            props::set_raw(obj, "apportionsSegmentWidthsByContent", v as u64);
            changed(obj);
            Ok(())
        }),
        ("setSpringLoaded:", |m| {
            let v = bool_arg(m, 2) as u64;
            props::set_raw(m.x(0), "isSpringLoaded", v);
            Ok(())
        }),
        ("insertSegmentWithTitle:atIndex:animated:", |m| {
            let (obj, title, at) = (m.x(0), m.x(2), m.x(3));
            let seg = segment_for_item(m, title)?;
            insert(obj, seg, at)
        }),
        ("insertSegmentWithImage:atIndex:animated:", |m| {
            let (obj, image, at) = (m.x(0), m.x(2), m.x(3));
            let seg = segment_for_item(m, image)?;
            insert(obj, seg, at)
        }),
        ("insertSegmentWithAction:atIndex:animated:", |m| {
            let (obj, action, at) = (m.x(0), m.x(2), m.x(3));
            let seg = segment_for_action(m, action)?;
            insert(obj, seg, at)
        }),
        ("removeSegmentAtIndex:animated:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let removed = with_segments(obj, |s| (i < s.len()).then(|| s.remove(i)));
            let Some(seg) = removed else {
                return Ok(());
            };
            let sel = props::get(obj, "selectedSegmentIndex");
            if sel != NO_SEGMENT {
                let sel = sel as usize;
                let v = match sel.cmp(&i) {
                    std::cmp::Ordering::Equal => NO_SEGMENT,
                    std::cmp::Ordering::Greater => (sel - 1) as u64,
                    std::cmp::Ordering::Less => sel as u64,
                };
                props::set_raw(obj, "selectedSegmentIndex", v);
            }
            changed(obj);
            release_segment(m, &seg)
        }),
        ("removeAllSegments", |m| {
            let obj = m.x(0);
            let segs = with_segments(obj, std::mem::take);
            props::set_raw(obj, "selectedSegmentIndex", NO_SEGMENT);
            changed(obj);
            for s in &segs {
                release_segment(m, s)?;
            }
            Ok(())
        }),
        ("setTitle:forSegmentAtIndex:", |m| {
            let (obj, title, i) = (m.x(0), m.x(2), m.x(3));
            let copy = if title != 0 {
                objc::send(m, title, "copy", &[])?
            } else {
                0
            };
            let exists = (i as usize) < segments(obj).len();
            if !exists {
                return objc::release(m, copy);
            }
            replace(m, obj, i, |s| std::mem::replace(&mut s.title, copy))
        }),
        ("titleForSegmentAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let t = segments(obj).get(i).map_or(0, |s| s.title);
            ret(m, t)
        }),
        ("setImage:forSegmentAtIndex:", |m| {
            let (obj, image, i) = (m.x(0), m.x(2), m.x(3));
            if (i as usize) >= segments(obj).len() {
                return Ok(());
            }
            objc::retain(image);
            replace(m, obj, i, |s| std::mem::replace(&mut s.image, image))
        }),
        ("imageForSegmentAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let v = segments(obj).get(i).map_or(0, |s| s.image);
            ret(m, v)
        }),
        ("setAction:forSegmentAtIndex:", |m| {
            let (obj, action, i) = (m.x(0), m.x(2), m.x(3));
            if (i as usize) >= segments(obj).len() {
                return Ok(());
            }
            let seg = segment_for_action(m, action)?;
            let old = with_segments(obj, |s| std::mem::replace(&mut s[i as usize], seg));
            changed(obj);
            release_segment(m, &old)
        }),
        ("actionForSegmentAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let v = segments(obj).get(i).map_or(0, |s| s.action);
            ret(m, v)
        }),
        ("segmentIndexForActionIdentifier:", |m| {
            let (obj, ident) = (m.x(0), m.x(2));
            let want = foundation::string_value(ident);
            let mut found = NO_SEGMENT;
            for (i, s) in segments(obj).iter().enumerate() {
                if s.action == 0 {
                    continue;
                }
                let id = objc::send(m, s.action, "identifier", &[])?;
                if want.is_some() && foundation::string_value(id) == want {
                    found = i as u64;
                    break;
                }
            }
            ret(m, found)
        }),
        ("setEnabled:forSegmentAtIndex:", |m| {
            let (obj, on, i) = (m.x(0), bool_arg(m, 2), m.x(3) as usize);
            with_segments(obj, |s| {
                if let Some(s) = s.get_mut(i) {
                    s.disabled = !on;
                }
            });
            Ok(())
        }),
        ("isEnabledForSegmentAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let on = segments(obj).get(i).is_some_and(|s| !s.disabled);
            ret_bool(m, on)
        }),
        ("setWidth:forSegmentAtIndex:", |m| {
            let (obj, w, i) = (m.x(0), m.d(0), m.x(2) as usize);
            with_segments(obj, |s| {
                if let Some(s) = s.get_mut(i) {
                    s.width = w.max(0.0);
                }
            });
            changed(obj);
            Ok(())
        }),
        ("widthForSegmentAtIndex:", |m| {
            let (obj, i) = (m.x(0), m.x(2) as usize);
            let w = segments(obj).get(i).map_or(0.0, |s| s.width);
            ret_f(m, w)
        }),
        ("setContentOffset:forSegmentAtIndex:", |_| Ok(())),
        ("contentOffsetForSegmentAtIndex:", |m| {
            ret_size(m, Size::default())
        }),
        ("setTitleTextAttributes:forState:", set_title_attributes),
        ("titleTextAttributesForState:", |m| {
            let (obj, state) = (m.x(0), m.x(2));
            let name = if state & STATE_SELECTED != 0 {
                "_selectedTitleAttributes"
            } else {
                "_normalTitleAttributes"
            };
            let v = props::get(obj, name);
            ret(m, v)
        }),
        ("setBackgroundImage:forState:barMetrics:", |_| Ok(())),
        ("backgroundImageForState:barMetrics:", |m| ret(m, 0)),
        (
            "setDividerImage:forLeftSegmentState:rightSegmentState:barMetrics:",
            |_| Ok(()),
        ),
        (
            "dividerImageForLeftSegmentState:rightSegmentState:barMetrics:",
            |m| ret(m, 0),
        ),
        ("intrinsicContentSize", |m| {
            let s = intrinsic_size(m.x(0));
            ret_size(m, s)
        }),
        ("sizeThatFits:", |m| {
            let s = intrinsic_size(m.x(0));
            ret_size(m, s)
        }),
        ("dealloc", |m| {
            let obj = m.x(0);
            let segs = SEGMENTS.with(|s| s.lock().unwrap().remove(&obj));
            for s in segs.iter().flatten() {
                release_segment(m, s)?;
            }
            let sup = objc::superclass(objc::class_named("UISegmentedControl").unwrap_or(0));
            objc::send_super(m, obj, sup, "dealloc", &[], &[]).map(drop)
        }),
    ] {
        im(cls, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_segments_share_the_width_and_fixed_ones_keep_theirs() {
        let f = split(250.0, &[0.0, 50.0, 0.0], &[30.0, 40.0, 90.0], false);
        assert_eq!(f, vec![(0.0, 100.0), (100.0, 50.0), (150.0, 100.0)]);
        let f = split(250.0, &[0.0, 50.0, 0.0], &[50.0, 40.0, 150.0], true);
        assert_eq!(f, vec![(0.0, 50.0), (50.0, 50.0), (100.0, 150.0)]);
    }
}
