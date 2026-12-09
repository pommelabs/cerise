//! A toolbar's items on screen: each `UIBarButtonItem` becomes a view
//! (its custom view, or a `_CeriseBarItemView` that draws the item),
//! laid out in a row with flexible and fixed spaces between them.
//!
//! Sources: Apple's public UIToolbar and UIBarButtonItem documentation
//! (developer.apple.com/documentation/uikit/uitoolbar,
//! .../uibarbuttonitem) for the API and its behaviour; sizes and colours
//! are measured from iOS 26 Simulator screenshots.

use cerise_abi::{HostFn, Machine, Result};

use super::{parts, view};
use crate::foundation::{self, collections, props};
use crate::graphics::{rounded_rect, Color, DrawOp, PathEl, Point, Rect, Size, Stroke};
use crate::objc::{self, Id};
use crate::text::{self, Face, Weight};

/// UIBarButtonSystemItem values, stored on an item plus one (so 0 means
/// none) as `_systemItem`.
const SYSTEM_DONE: u64 = 0;
const SYSTEM_CANCEL: u64 = 1;
const SYSTEM_EDIT: u64 = 2;
const SYSTEM_SAVE: u64 = 3;
const SYSTEM_FLEXIBLE: u64 = 5;
const SYSTEM_FIXED: u64 = 6;
const SYSTEM_SEARCH: u64 = 12;
/// UIBarButtonItemStyleProminent (formerly Done).
const STYLE_PROMINENT: u64 = 2;

/// An item's glass circle on iOS 26.
const ITEM_SIZE: f64 = 48.0;
/// The space from the bar's edges to its first and last items.
const EDGE_MARGIN: f64 = 28.0;
/// The space between neighbouring items with no space item between them.
const ITEM_SPACING: f64 = 8.0;
/// Space either side of a title in its capsule.
const TITLE_PADDING: f64 = 16.0;
const TITLE_SIZE: f64 = 17.0;

crate::process_local! {
    /// The views a toolbar shows for its items, by toolbar, each with its
    /// item. The toolbar retains them.
    static ITEM_VIEWS: std::sync::Mutex<std::collections::HashMap<Id, Vec<(Id, Id)>>> =
        std::sync::Mutex::new(std::collections::HashMap::new());
}

fn system_item(item: Id) -> Option<u64> {
    props::get(item, "_systemItem").checked_sub(1)
}

/// What an item takes up in a row.
enum Slot {
    Flexible,
    Fixed(f64),
    View(Id),
}

/// The title an item shows: its own, or its system item's.
fn item_title(item: Id) -> Option<String> {
    if let Some(t) = foundation::string_value(props::get(item, "title")).filter(|t| !t.is_empty()) {
        return Some(t);
    }
    let t = match system_item(item)? {
        SYSTEM_DONE => "Done",
        SYSTEM_CANCEL => "Cancel",
        SYSTEM_EDIT => "Edit",
        SYSTEM_SAVE => "Save",
        _ => return None,
    };
    Some(t.to_string())
}

fn title_face(item: Id) -> Face {
    let bold =
        system_item(item) == Some(SYSTEM_DONE) || props::get(item, "style") == STYLE_PROMINENT;
    Face::system(
        if bold {
            Weight::Semibold
        } else {
            Weight::Regular
        },
        TITLE_SIZE,
    )
}

/// The size of the view drawing an item in a bar `height` tall: a circle
/// round an image (or an empty system item), or a capsule round a title.
pub(crate) fn item_size(item: Id, height: f64) -> Size {
    if props::get(item, "_isBack") != 0 {
        return Size {
            width: height,
            height,
        };
    }
    let image = props::get(item, "image");
    if image == 0 {
        if let Some(t) = item_title(item) {
            let w = text::shape_line(title_face(item), TITLE_SIZE, &t).width;
            return Size {
                width: (w + 2.0 * TITLE_PADDING).max(height).ceil(),
                height,
            };
        }
    }
    let s = super::image::image_size(image);
    Size {
        width: height.max(s.width + 16.0),
        height,
    }
}

/// A custom view's size: its frame's, or what it says fits.
fn custom_size(m: &mut dyn Machine, v: Id, height: f64) -> Result<Size> {
    let f = view::view(v, |d| d.frame);
    if f.width > 0.0 && f.height > 0.0 {
        return Ok(Size {
            width: f.width,
            height: f.height,
        });
    }
    objc::send(m, v, "intrinsicContentSize", &[])?;
    let (w, h) = (m.d(0), m.d(1));
    Ok(Size {
        width: if w > 0.0 { w } else { f.width },
        height: if h > 0.0 { h } else { f.height.max(height) },
    })
}

/// The views showing `items` in `bar`: each item's custom view, or a
/// `_CeriseBarItemView` (reused from the last call when the item is the
/// same). Views no longer shown leave the bar and new ones join it.
pub(crate) fn sync_views(m: &mut dyn Machine, bar: Id, items: &[Id]) -> Result<Vec<Id>> {
    let old = ITEM_VIEWS.with(|v| v.lock().unwrap().remove(&bar).unwrap_or_default());
    let mut views: Vec<(Id, Id)> = Vec::new();
    for &item in items {
        let custom = props::get(item, "customView");
        let v = if custom != 0 {
            objc::retain(custom)
        } else if let Some(&(_, v)) = old
            .iter()
            .find(|&&(i, v)| i == item && objc::is_kind_of(v, "_CeriseBarItemView"))
        {
            objc::retain(v)
        } else {
            let cls = objc::class_named("_CeriseBarItemView").unwrap_or(0);
            let v = objc::send(m, cls, "alloc", &[])?;
            let v = objc::send_f(m, v, "initWithFrame:", &[], &[0.0; 4])?;
            props::set_object(m, v, "_item", item)?;
            v
        };
        views.push((item, v));
    }
    for &(_, v) in &old {
        if !views.iter().any(|&(_, n)| n == v) && view::view(v, |d| d.superview) == bar {
            view::remove_from_superview(m, v)?;
        }
    }
    for &(_, v) in &views {
        if view::view(v, |d| d.superview) != bar {
            view::add_subview(m, bar, v)?;
        }
    }
    let shown = views.iter().map(|&(_, v)| v).collect();
    ITEM_VIEWS.with(|v| v.lock().unwrap().insert(bar, views));
    for (_, v) in old {
        objc::release(m, v)?;
    }
    Ok(shown)
}

/// The size of the view showing `item` in a bar `height` tall.
pub(crate) fn view_size(m: &mut dyn Machine, item: Id, v: Id, height: f64) -> Result<Size> {
    if props::get(item, "customView") == v {
        custom_size(m, v, height)
    } else {
        Ok(item_size(item, height))
    }
}

/// Puts the toolbar's items in a row: views for the items, fixed spaces at
/// their width, and what's left shared between flexible spaces.
pub(crate) fn layout(m: &mut dyn Machine, bar: Id) -> Result<()> {
    let items: Vec<Id> = collections::items(props::get(bar, "items"))
        .into_iter()
        .filter(|&i| props::get(i, "isHidden") & 0xff == 0)
        .collect();
    let shown: Vec<Id> = items
        .iter()
        .copied()
        .filter(|&i| !matches!(system_item(i), Some(SYSTEM_FLEXIBLE | SYSTEM_FIXED)))
        .collect();
    let views = sync_views(m, bar, &shown)?;
    let mut next = views.into_iter();
    let mut slots = Vec::new();
    for &item in &items {
        slots.push(match system_item(item) {
            Some(SYSTEM_FLEXIBLE) => Slot::Flexible,
            Some(SYSTEM_FIXED) => Slot::Fixed(props::get_f64(item, "width").max(0.0)),
            _ => Slot::View(next.next().unwrap_or(0)),
        });
    }

    let (w, h) = view::view(bar, |d| (d.frame.width, d.frame.height));
    let mut sizes = Vec::with_capacity(slots.len());
    for (slot, item) in slots.iter().zip(&items) {
        sizes.push(match slot {
            Slot::View(v) => Some(view_size(m, *item, *v, ITEM_SIZE)?),
            _ => None,
        });
    }
    let mut used = 0.0;
    let mut flexible = 0;
    for (i, slot) in slots.iter().enumerate() {
        match slot {
            Slot::Flexible => flexible += 1,
            Slot::Fixed(fw) => used += fw,
            Slot::View(_) => {
                used += sizes[i].map_or(0.0, |s| s.width);
                // Neighbouring views keep a gap.
                if i > 0 && matches!(slots[i - 1], Slot::View(_)) {
                    used += ITEM_SPACING;
                }
            }
        }
    }
    let share = if flexible > 0 {
        ((w - 2.0 * EDGE_MARGIN - used) / flexible as f64).max(0.0)
    } else {
        0.0
    };
    let mut x = EDGE_MARGIN;
    let mut frames: Vec<(usize, Rect)> = Vec::new();
    for (i, slot) in slots.iter().enumerate() {
        match slot {
            Slot::Flexible => x += share,
            Slot::Fixed(fw) => x += fw,
            Slot::View(_) => {
                if i > 0 && matches!(slots[i - 1], Slot::View(_)) {
                    x += ITEM_SPACING;
                }
                let s = sizes[i].unwrap_or_default();
                frames.push((
                    i,
                    Rect::new(x, ((h - s.height) / 2.0).round(), s.width, s.height),
                ));
                x += s.width;
            }
        }
    }
    center_middle_group(&slots, &mut frames, w);
    for (i, frame) in frames {
        if let Slot::View(v) = slots[i] {
            view::set_frame(m, v, frame)?;
        }
    }
    Ok(())
}

/// Centres in the bar the one group of items that has flexible space on
/// both sides, where it fits between its neighbours: Firefox's History
/// toolbar (delete, flexible space, search, flexible space) shows its
/// search button in the middle of the bar in the iOS 27.2 Simulator, not
/// in the middle of the space the delete button leaves.
fn center_middle_group(slots: &[Slot], frames: &mut [(usize, Rect)], width: f64) {
    let flexible = |i: Option<usize>| {
        i.and_then(|i| slots.get(i))
            .is_some_and(|s| matches!(s, Slot::Flexible))
    };
    // Runs of neighbouring views, as ranges into `frames`.
    let mut groups: Vec<(usize, usize)> = Vec::new();
    for (k, &(i, _)) in frames.iter().enumerate() {
        match groups.last_mut() {
            Some((_, end)) if frames[*end].0 + 1 == i => *end = k,
            _ => groups.push((k, k)),
        }
    }
    let middle: Vec<(usize, usize)> = groups
        .iter()
        .copied()
        .filter(|&(a, b)| flexible(frames[a].0.checked_sub(1)) && flexible(Some(frames[b].0 + 1)))
        .collect();
    let [(a, b)] = middle[..] else { return };
    let left = frames[a].1.x;
    let right = frames[b].1.x + frames[b].1.width;
    let target = (width - (right - left)) / 2.0;
    let low = if a > 0 {
        frames[a - 1].1.x + frames[a - 1].1.width + ITEM_SPACING
    } else {
        EDGE_MARGIN
    };
    let high = if b + 1 < frames.len() {
        frames[b + 1].1.x - ITEM_SPACING - (right - left)
    } else {
        width - EDGE_MARGIN - (right - left)
    };
    if low > high {
        return;
    }
    let dx = target.clamp(low, high) - left;
    for f in &mut frames[a..=b] {
        f.1.x += dx;
    }
}

/// Lets go of a toolbar's item views as it goes away.
pub(crate) fn forget(m: &mut dyn Machine, bar: Id) -> Result<()> {
    let views = ITEM_VIEWS.with(|v| v.lock().unwrap().remove(&bar).unwrap_or_default());
    for (_, v) in views {
        objc::release(m, v)?;
    }
    Ok(())
}

/// A tap on an item's view: performs its primary action, or sends its
/// action to its target (or up the responder chain) from the item.
pub(crate) fn tapped(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let item = props::get(obj, "_item");
    if item == 0 || props::get(item, "isEnabled") & 0xff == 0 {
        return Ok(());
    }
    if props::get(item, "_isBack") != 0 {
        return super::navbar::back_tapped(m, item);
    }
    let primary = props::get(item, "primaryAction");
    if primary != 0 {
        return super::button::perform(m, primary, item);
    }
    let (action, target) = (props::get(item, "action"), props::get(item, "target"));
    if action == 0 {
        // An item with a menu and no action opens its menu.
        let overflow = props::get(item, "_overflowElement");
        let elements = if overflow != 0 {
            vec![overflow]
        } else {
            let menu = props::get(item, "menu");
            if menu == 0 {
                return Ok(());
            }
            vec![menu]
        };
        return super::menu::show(m, obj, &elements, item);
    }
    let app = objc::class_named("UIApplication").unwrap_or(0);
    let app = objc::send(m, app, "sharedApplication", &[])?;
    objc::send(
        m,
        app,
        "sendAction:to:from:forEvent:",
        &[action, target, item, 0],
    )
    .map(drop)
}

/// The rim of a glass circle or capsule. It catches the light by where it
/// faces: the iOS 27.2 Simulator draws it about 32% black where it faces
/// sideways and 10% where it faces up or down, smoothly between, with a
/// white highlight just inside along the top and bottom (Firefox's back
/// button, sampled every 45°).
/// The rim's centre lies this far outside the shape (a negative inset):
/// the Simulator's darkest rim pixels straddle the edge.
const RIM_OUT: f64 = -0.2;

pub(crate) fn glass_rim_ops(
    rect: Rect,
    r: f64,
    dark: bool,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let cy = rect.y + rect.height / 2.0;
    let (left, right) = (rect.x + r, rect.x + rect.width - r);
    let rim = |nx: f64| 0.10 + 0.22 * nx.abs().powf(1.5);
    let mut push = |a: Point, b: Point, color: Color, width: f64| {
        ops.push(DrawOp::Path {
            path: vec![PathEl::MoveTo(a), PathEl::LineTo(b)],
            color,
            stroke: Some(Stroke {
                width,
                dash: None,
                round_cap: false,
            }),
            clip,
        });
    };
    // Each end is a half circle, from the top (-π/2) round to the bottom
    // (π/2): the right one facing +x, the left one mirrored. `inset` moves
    // a point inside the outline.
    let at = |cx: f64, side: f64, t: f64, inset: f64| Point {
        x: cx + side * (r - inset) * t.cos(),
        y: cy + (r - inset) * t.sin(),
    };
    let steps = 24;
    let step = std::f64::consts::PI / f64::from(steps);
    let highlight = if dark { 0.25 } else { 0.9 };
    let start = -std::f64::consts::FRAC_PI_2;
    for (cx, side) in [(right, 1.0), (left, -1.0)] {
        for i in 0..steps {
            let t0 = start + f64::from(i) * step;
            let t1 = t0 + step;
            let mid = (t0 + t1) / 2.0;
            let color = Color::rgba(0.0, 0.0, 0.0, rim(mid.cos()) * alpha);
            push(
                at(cx, side, t0, RIM_OUT),
                at(cx, side, t1, RIM_OUT),
                color,
                0.5,
            );
            let shine = highlight * mid.sin().abs() * alpha;
            if shine > 0.01 {
                let white = Color::rgba(1.0, 1.0, 1.0, shine);
                push(at(cx, side, t0, 0.6), at(cx, side, t1, 0.6), white, 0.67);
            }
        }
    }
    // A capsule's straight top and bottom edges.
    if right > left {
        for (y, inner) in [(cy - r, cy - r + 0.6), (cy + r, cy + r - 0.6)] {
            let y = y + (y - cy).signum() * -RIM_OUT;
            let (a, b) = (Point { x: left, y }, Point { x: right, y });
            push(a, b, Color::rgba(0.0, 0.0, 0.0, rim(0.0) * alpha), 0.5);
            let (a, b) = (Point { x: left, y: inner }, Point { x: right, y: inner });
            push(a, b, Color::rgba(1.0, 1.0, 1.0, highlight * alpha), 0.67);
        }
    }
}

/// Light glass: what is behind it, a little blurred and its colour
/// deepened, under a grey sheet (see [`glass_shape_ops`]).
pub(crate) const LIGHT_GLASS: Color = Color {
    r: 0.9635,
    g: 0.9635,
    b: 0.9635,
    a: 0.55,
};
const LIGHT_GLASS_SATURATION: f64 = 2.06;
const LIGHT_GLASS_BLUR: f64 = 2.0;

/// A glass circle or capsule: a soft shadow under it, its fill, and the
/// rim (a hairline for a prominent, tinted one).
pub(crate) fn glass_shape_ops(
    rect: Rect,
    glass: Color,
    prominent: bool,
    dark: bool,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let r = rect.height.min(rect.width) / 2.0;
    let shape = rounded_rect(rect, [r; 4]);
    // A soft shadow under the glass, none above it: the iOS 27.2 Simulator
    // darkens the bar 3/255 under Firefox's back button, fading over about
    // 10pt, and not at all above or beside it.
    let below = rounded_rect(
        Rect::new(rect.x, rect.y + 4.0, rect.width, rect.height),
        [r; 4],
    );
    ops.push(DrawOp::Shadow {
        path: below,
        color: Color::rgba(0.0, 0.0, 0.0, 0.02 * alpha),
        blur: 4.0,
        clip,
    });
    if !prominent && !dark {
        // Light glass deepens the colour of what is behind it before its
        // grey sheet goes over: on VLC's purple album header (#81479E) the
        // iOS 27.2 Simulator's back button is #D49EEF, and over white it is
        // #F9F9FA. Saturation x2.06, then #F6F6F6 at 55%, gives both.
        ops.push(DrawOp::Backdrop {
            path: shape.clone(),
            blur: LIGHT_GLASS_BLUR,
            saturation: LIGHT_GLASS_SATURATION,
            clip,
        });
    }
    ops.push(DrawOp::Path {
        path: shape.clone(),
        color: glass.with_alpha_scaled(alpha),
        stroke: None,
        clip,
    });
    if prominent {
        ops.push(DrawOp::Path {
            path: shape,
            color: Color::rgba(0.0, 0.0, 0.0, 0.08 * alpha),
            stroke: Some(Stroke::solid(0.5)),
            clip,
        });
    } else {
        glass_rim_ops(rect, r, dark, alpha, clip, ops);
    }
}

/// Draws the shared glass capsule behind a group of navigation bar items.
pub(crate) fn group_ops(
    obj: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let dark = super::traits::interface_style(obj) == super::traits::DARK;
    let glass = if dark {
        Color::rgba(1.0, 1.0, 1.0, 0.14)
    } else {
        LIGHT_GLASS
    };
    glass_shape_ops(rect, glass, false, dark, alpha, clip, ops);
}

/// How an item's glyph is coloured: its colour, and the share of its
/// opacity it keeps (less when the item is disabled), and whether the
/// item is prominent.
fn glyph_style(obj: Id, item: Id) -> (Color, f64, bool) {
    let enabled = props::get(item, "isEnabled") & 0xff != 0;
    let tint = super::style::color_value(props::get(item, "tintColor"))
        .unwrap_or_else(|| super::image::view_tint(obj));
    // A prominent item tinted clear is plain glass: Firefox's tab tray
    // tints its delete and new-tab buttons `.clear`, and the iOS 27.2
    // Simulator draws them like any other glass item.
    let prominent = props::get(item, "style") == STYLE_PROMINENT && tint.a > 0.0;
    let dark = super::traits::interface_style(obj) == super::traits::DARK;
    // Plain glass draws its glyph in the label colour, not the bar's tint:
    // Firefox tints its navigation bar purple, and the iOS 27.2 Simulator
    // still draws the back chevron and the Edit button in black. An item's
    // own tint colour still applies.
    let own_tint = super::style::color_value(props::get(item, "tintColor"))
        .filter(|_| props::get(item, "tintColor") != 0);
    let fg = if prominent {
        Color::rgba(1.0, 1.0, 1.0, 1.0)
    } else if let Some(t) = own_tint.filter(|t| t.a > 0.0) {
        t
    } else if dark {
        Color::rgba(1.0, 1.0, 1.0, 1.0)
    } else {
        Color::rgba(0.0, 0.0, 0.0, 1.0)
    };
    let image = props::get(item, "image");
    // A disabled item dims what it tints. An always-original image keeps
    // its colours: Firefox's private tab tray disables its delete button
    // (no private tabs), whose glyph it draws always-original, and the
    // iOS 27.2 Simulator shows it at full strength.
    let dims = image == 0 || super::image::takes_tint(image) || props::get(item, "_isBack") != 0;
    let share = if enabled || !dims { 1.0 } else { 0.35 };
    (fg, share, prominent)
}

/// Draws an item: a glass circle or capsule (filled with the item's tint
/// when it is prominent), and the back chevron or search glyph. An
/// item's image or title is an image view or label over it (see
/// [`sync_parts`]).
pub(crate) fn item_ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let item = props::get(obj, "_item");
    if item == 0 {
        return;
    }
    let (fg, share, prominent) = glyph_style(obj, item);
    let tint = super::style::color_value(props::get(item, "tintColor"))
        .unwrap_or_else(|| super::image::view_tint(obj));
    // Under the dark appearance, glass is a faint white sheen (Firefox's
    // private tab tray in the iOS 27.2 Simulator).
    let dark = super::traits::interface_style(obj) == super::traits::DARK;
    let glass = if prominent {
        tint
    } else if dark {
        Color::rgba(1.0, 1.0, 1.0, 0.14)
    } else {
        LIGHT_GLASS
    };
    // An item in a group of items on one capsule (a navigation bar's
    // neighbouring plain items) draws only its glyph; the group draws the
    // glass.
    let grouped = props::get(obj, "_grouped") != 0 && !prominent;
    if !grouped {
        glass_shape_ops(rect, glass, prominent, dark, alpha, clip, ops);
    }
    let fg_alpha = alpha * share;
    let image = props::get(item, "image");
    if props::get(item, "_isBack") != 0 {
        // A chevron pointing back, like SF Symbols' chevron.backward,
        // placed and weighted as the iOS 27.2 Simulator draws it in a 44pt
        // circle: ink 11 × 18.67pt, its point 7pt left of the centre.
        let (cx, cy) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0 + 0.2);
        let path = vec![
            PathEl::MoveTo(Point {
                x: cx + 2.3,
                y: cy - 7.9,
            }),
            PathEl::LineTo(Point { x: cx - 5.1, y: cy }),
            PathEl::LineTo(Point {
                x: cx + 2.3,
                y: cy + 7.9,
            }),
        ];
        ops.push(DrawOp::Path {
            path,
            color: fg.with_alpha_scaled(fg_alpha),
            stroke: Some(Stroke {
                width: 2.7,
                dash: None,
                round_cap: true,
            }),
            clip,
        });
    } else if image == 0 && system_item(item) == Some(SYSTEM_SEARCH) {
        // A magnifying glass, as the search system item shows (a ring
        // and its handle, sized like a 20pt symbol).
        let (cx, cy) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        let ring = Rect::new(cx - 8.0, cy - 8.0, 13.0, 13.0);
        let c = fg.with_alpha_scaled(fg_alpha);
        ops.push(DrawOp::Path {
            path: rounded_rect(ring, [ring.width / 2.0; 4]),
            color: c,
            stroke: Some(Stroke::solid(2.0)),
            clip,
        });
        ops.push(DrawOp::Path {
            path: vec![
                PathEl::MoveTo(Point {
                    x: ring.x + ring.width - 1.6,
                    y: ring.y + ring.height - 1.6,
                }),
                PathEl::LineTo(Point {
                    x: cx + 8.5,
                    y: cy + 8.5,
                }),
            ],
            color: c,
            stroke: Some(Stroke {
                width: 2.2,
                dash: None,
                round_cap: true,
            }),
            clip,
        });
    }
}

/// Shows an item's image, or else its title, centred in the item view.
/// The symbol a system item shows when it has no title (as iOS 26 draws
/// a close item as an × in a glass circle).
fn system_symbol(item: Id) -> Option<&'static str> {
    Some(match system_item(item)? {
        4 => "plus",
        7 => "square.and.pencil",
        9 => "square.and.arrow.up",
        10 => "folder",
        11 => "book",
        13 => "arrow.clockwise",
        14 | 24 => "xmark",
        15 => "camera",
        16 => "trash",
        17 => "play.fill",
        18 => "pause.fill",
        19 => "backward.fill",
        20 => "forward.fill",
        _ => return None,
    })
}

/// The image an item shows: its own, or its system item's symbol.
fn shown_image(m: &mut dyn Machine, item: Id) -> Result<Id> {
    let image = props::get(item, "image");
    if image != 0 {
        return Ok(image);
    }
    let Some(name) = system_symbol(item) else {
        return Ok(0);
    };
    let cached = props::get(item, "_systemImage");
    if cached != 0 {
        return Ok(cached);
    }
    let cls = objc::class_named("UIImage").unwrap_or(0);
    let image = objc::send(m, cls, "systemImageNamed:", &[foundation::string(name)])?;
    props::set_object(m, item, "_systemImage", image)?;
    Ok(image)
}

pub(crate) fn sync_parts(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let item = props::get(obj, "_item");
    let image = if item == 0 { 0 } else { shown_image(m, item)? };
    let back = item != 0 && props::get(item, "_isBack") != 0;
    let title = if item == 0 || back || image != 0 {
        None
    } else {
        item_title(item)
    };
    let bounds = view::view(obj, |v| Rect::new(0.0, 0.0, v.frame.width, v.frame.height));
    let (fg, share, _) = if item == 0 {
        (Color::rgba(0.0, 0.0, 0.0, 1.0), 1.0, false)
    } else {
        glyph_style(obj, item)
    };
    if image != 0 && !back {
        let s = super::image::image_size(image);
        let at = Rect::new(
            (bounds.width - s.width) / 2.0,
            (bounds.height - s.height) / 2.0,
            s.width,
            s.height,
        );
        parts::image(m, obj, "_itemImage", image, fg, share, at)?;
    } else {
        parts::hide(m, obj, "_itemImage")?;
    }
    match title {
        Some(t) => {
            parts::label(
                m,
                obj,
                "_itemTitle",
                &parts::Text {
                    text: &t,
                    face: title_face(item),
                    size: TITLE_SIZE,
                    color: fg.with_alpha_scaled(share),
                    alignment: parts::ALIGN_CENTER,
                    lines: 1,
                    line_spacing: 0.0,
                    frame: bounds,
                },
            )?;
        }
        None => parts::hide(m, obj, "_itemTitle")?,
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let control = objc::class_named("UIControl").expect("UIControl first");
    let cls = define_class("_CeriseBarItemView", Some(control), false);
    props::objects(cls, &["_item"]);
    im(cls, "intrinsicContentSize", |m| {
        let obj = m.x(0);
        let height = view::view(obj, |d| d.frame.height);
        let height = if height > 0.0 { height } else { ITEM_SIZE };
        let s = item_size(props::get(obj, "_item"), height);
        super::ret_size(m, s)
    });

    // The glass behind a group of navigation bar items.
    define_class("_CeriseBarGroupView", Some(view::view_class()), false);

    let toolbar = objc::class_named("UIToolbar").expect("UIToolbar first");
    for (sel, f) in [
        (
            "layoutSubviews",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                layout(m, obj)
            }) as HostFn,
        ),
        ("dealloc", |m| {
            let obj = m.x(0);
            forget(m, obj)?;
            let sup = objc::superclass(objc::class_named("UIToolbar").unwrap_or(0));
            objc::send_super(m, obj, sup, "dealloc", &[], &[]).map(drop)
        }),
    ] {
        im(toolbar, sel, f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A glass circle's rim is darkest where it faces sideways and has a
    /// white highlight inside along the top, as the iOS 27.2 Simulator
    /// draws Firefox's back button.
    #[test]
    fn glass_rim_is_darker_at_the_sides_with_a_top_highlight() {
        let mut ops = Vec::new();
        glass_rim_ops(
            Rect::new(16.0, 78.0, 44.0, 44.0),
            22.0,
            false,
            1.0,
            None,
            &mut ops,
        );
        let strokes: Vec<(Point, Color)> = ops
            .iter()
            .filter_map(|op| match op {
                DrawOp::Path { path, color, .. } => match (path.first(), path.get(1)) {
                    (Some(PathEl::MoveTo(a)), Some(PathEl::LineTo(b))) => Some((
                        Point {
                            x: (a.x + b.x) / 2.0,
                            y: (a.y + b.y) / 2.0,
                        },
                        *color,
                    )),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let darkest = |near: Point| {
            strokes
                .iter()
                .filter(|(p, c)| c.r == 0.0 && (p.x - near.x).hypot(p.y - near.y) < 3.0)
                .map(|(_, c)| c.a)
                .fold(0.0, f64::max)
        };
        let side = darkest(Point { x: 60.0, y: 100.0 });
        let top = darkest(Point { x: 38.0, y: 78.0 });
        assert!(side > 0.3 && top < 0.12, "side {side}, top {top}");
        let shine = strokes
            .iter()
            .filter(|(p, c)| c.r == 1.0 && p.y < 80.0 && (p.x - 38.0).abs() < 3.0)
            .map(|(_, c)| c.a)
            .fold(0.0, f64::max);
        assert!(shine > 0.8, "top highlight {shine}");
    }

    /// Delete, flexible space, search, flexible space, as Firefox's
    /// HistoryPanel lays out its toolbar: the search button is centred in
    /// the bar, and an item that would collide stays clear of its neighbour.
    #[test]
    fn middle_group_is_centred() {
        let slots = [Slot::View(1), Slot::Flexible, Slot::View(1), Slot::Flexible];
        let mut frames = vec![
            (0, Rect::new(EDGE_MARGIN, 0.0, 44.0, 44.0)),
            (2, Rect::new(200.0, 0.0, 44.0, 44.0)),
        ];
        center_middle_group(&slots, &mut frames, 402.0);
        assert_eq!(frames[1].1.x + 22.0, 201.0);
        assert_eq!(frames[0].1.x, EDGE_MARGIN);

        let mut wide = vec![
            (0, Rect::new(EDGE_MARGIN, 0.0, 180.0, 44.0)),
            (2, Rect::new(300.0, 0.0, 44.0, 44.0)),
        ];
        center_middle_group(&slots, &mut wide, 402.0);
        assert_eq!(wide[1].1.x, EDGE_MARGIN + 180.0 + ITEM_SPACING);
    }
}
