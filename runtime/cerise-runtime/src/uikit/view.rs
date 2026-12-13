//! `UIResponder`, `UIView`, `UIWindow`, `UILabel` and `UIViewController`,
//! plus turning a window's view tree into a display list.

use cerise_abi::{HostFn, Machine, Result, Trap};

use super::{
    bool_arg, point_arg, rect_arg, ret, ret_bool, ret_f, ret_point, ret_rect, ret_size, size_arg,
    store_strong,
};
use crate::foundation;
use crate::graphics::{Color, DrawOp, Glyph, Point, Rect, Size, ViewNode};
use crate::objc::{self, Class, Id, Payload};
use crate::text;
use crate::uikit::{image, style};

// UIViewAutoresizing
const FLEX_LEFT: u64 = 1 << 0;
const FLEX_WIDTH: u64 = 1 << 1;
const FLEX_RIGHT: u64 = 1 << 2;
const FLEX_TOP: u64 = 1 << 3;
const FLEX_HEIGHT: u64 = 1 << 4;
const FLEX_BOTTOM: u64 = 1 << 5;

// NSTextAlignment
const ALIGN_CENTER: i64 = 1;
const ALIGN_RIGHT: i64 = 2;

pub struct ViewData {
    pub frame: Rect,
    pub bounds_origin: Point,
    pub background: Id,
    pub alpha: f64,
    pub hidden: bool,
    pub autoresizing: u64,
    pub content_mode: i64,
    pub translates_autoresizing: bool,
    pub clips: bool,
    /// Unretained.
    pub superview: Id,
    pub subviews: Vec<Id>,
    /// The view controller whose view this is. Unretained.
    pub view_controller: Id,
    pub needs_layout: bool,
    pub label: Option<LabelData>,
    pub window: Option<WindowData>,
    /// `Some` for image views: the `UIImage`, retained.
    pub image: Option<Id>,
    /// What the view's `drawRect:` drew, in its backing store's
    /// coordinates (the bounds' top left is the origin), and the size it
    /// drew at.
    pub content: Option<(Size, Vec<DrawOp>)>,
    pub needs_display: bool,
}

impl Default for ViewData {
    fn default() -> Self {
        ViewData {
            frame: Rect::default(),
            bounds_origin: Point::default(),
            background: 0,
            alpha: 1.0,
            hidden: false,
            autoresizing: 0,
            content_mode: 0,
            translates_autoresizing: true,
            clips: false,
            superview: 0,
            subviews: Vec::new(),
            view_controller: 0,
            needs_layout: true,
            label: None,
            window: None,
            image: None,
            content: None,
            needs_display: true,
        }
    }
}

pub struct LabelData {
    pub text: Id,
    /// The `attributedText` set, if any (a copy); `text` then holds its
    /// characters.
    pub attributed: Id,
    pub font: Id,
    pub color: Id,
    pub alignment: i64,
    pub lines: i64,
}

#[derive(Default)]
pub struct WindowData {
    /// Unretained, like UIKit's weak `windowScene`.
    pub scene: Id,
    pub root: Id,
    pub key: bool,
}

impl Payload for ViewData {
    fn references(&self) -> Vec<Id> {
        let mut refs = vec![self.background];
        refs.extend(&self.subviews);
        if let Some(l) = &self.label {
            refs.extend([l.text, l.attributed, l.font, l.color]);
        }
        if let Some(w) = &self.window {
            refs.push(w.root);
        }
        refs.extend(self.image);
        refs
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

#[derive(Default)]
pub struct ViewControllerData {
    pub view: Id,
    /// The controller itself, which its view points back to.
    pub controller: Id,
    pub title: Id,
    pub will_appear_sent: bool,
    pub did_appear_sent: bool,
    /// Child view controllers, retained.
    pub children: Vec<Id>,
    /// The parent view controller (not retained: it retains this one).
    pub parent: Id,
}

impl Payload for ViewControllerData {
    fn references(&self) -> Vec<Id> {
        let mut r = vec![self.view, self.title];
        r.extend(&self.children);
        r
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// A view that goes away while a subview lives on (a touch or the app still
/// holds it) leaves that subview without a superview, as on iOS, so walking
/// up from it never reaches freed memory.
impl Drop for ViewData {
    fn drop(&mut self) {
        for &s in &self.subviews {
            objc::try_payload(s, |d: &mut ViewData| d.superview = 0);
        }
    }
}

/// A controller that goes away while its view lives on (a superview still
/// holds it) stops being the view's controller, as on iOS, so layout doesn't
/// send `viewWillLayoutSubviews` to a freed object. The view is still alive
/// here: the payload's references are released after it is dropped.
impl Drop for ViewControllerData {
    fn drop(&mut self) {
        for &c in &self.children {
            objc::try_payload(c, |d: &mut ViewControllerData| d.parent = 0);
        }
        if self.view != 0 && self.controller != 0 {
            view(self.view, |v| {
                if v.view_controller == self.controller {
                    v.view_controller = 0;
                }
            });
        }
    }
}

#[derive(Clone, Copy)]
struct Classes {
    view: Class,
}

crate::process_local! {
    static CLASSES: crate::process::Cell<Option<Classes>> = const { crate::process::Cell::new(None) };
}

pub fn view_class() -> Class {
    CLASSES.with(|c| c.get()).expect("UIKit not set up").view
}

pub fn view<R>(obj: Id, f: impl FnOnce(&mut ViewData) -> R) -> R {
    objc::payload(obj, f)
}

pub(crate) fn vc<R>(obj: Id, f: impl FnOnce(&mut ViewControllerData) -> R) -> R {
    objc::payload(obj, f)
}

fn bounds(obj: Id) -> Rect {
    view(obj, |v| {
        Rect::new(
            v.bounds_origin.x,
            v.bounds_origin.y,
            v.frame.width,
            v.frame.height,
        )
    })
}

// ---- UIResponder -------------------------------------------------------

fn responder_next(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let next = if objc::is_kind_of(obj, "UIView") {
        view(obj, |v| {
            if v.view_controller != 0 {
                v.view_controller
            } else {
                v.superview
            }
        })
    } else if objc::is_kind_of(obj, "UIViewController") {
        let view_obj = vc(obj, |c| c.view);
        if view_obj != 0 {
            view(view_obj, |v| v.superview)
        } else {
            0
        }
    } else {
        0
    };
    ret(m, next)
}

fn no(m: &mut dyn Machine) -> Result<()> {
    ret_bool(m, false)
}

fn yes(m: &mut dyn Machine) -> Result<()> {
    ret_bool(m, true)
}

fn nothing(_: &mut dyn Machine) -> Result<()> {
    Ok(())
}

// ---- UIView -------------------------------------------------------------

fn view_init_with_frame(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let frame = rect_arg(m, 0);
    view(obj, |v| v.frame = frame);
    if objc::is_kind_of(obj, "UILabel") {
        view(obj, |v| {
            v.label.get_or_insert(LabelData {
                text: 0,
                attributed: 0,
                font: 0,
                color: 0,
                alignment: 4,
                lines: 1,
            });
        });
    }
    if objc::is_kind_of(obj, "UIImageView") {
        view(obj, |v| {
            v.image.get_or_insert(0);
        });
    }
    if objc::is_kind_of(obj, "UIScrollView") {
        // Scroll views clip their content.
        view(obj, |v| v.clips = true);
    }
    if objc::is_kind_of(obj, "UIWindow") {
        view(obj, |v| {
            v.window.get_or_insert_with(WindowData::default);
            // Windows start hidden until made visible.
            v.hidden = true;
        });
        if window_scene(obj) == 0 {
            crate::uikit::app::sceneless_add(obj);
        }
    }
    crate::services::apply_appearance(m, obj)?;
    ret(m, obj)
}

fn view_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = objc::send_f(m, obj, "initWithFrame:", &[], &[0.0; 4])?;
    ret(m, v)
}

fn view_frame(m: &mut dyn Machine) -> Result<()> {
    let r = view(m.x(0), |v| v.frame);
    ret_rect(m, r)
}

/// Sets a view's frame, resizing autoresizing subviews when its size changes.
pub(crate) fn set_frame(m: &mut dyn Machine, obj: Id, frame: Rect) -> Result<()> {
    let (old, subviews) = view(obj, |v| {
        let old = v.frame;
        if old != frame {
            super::autolayout::frame_changed();
        }
        v.frame = frame;
        if old.width != frame.width || old.height != frame.height {
            v.needs_layout = true;
        }
        (old, v.subviews.clone())
    });
    // `autoresizesSubviews` off leaves the subviews where they are.
    if (old.width == frame.width && old.height == frame.height)
        || crate::foundation::props::get(obj, "_noAutoresizing") != 0
    {
        return Ok(());
    }
    for sub in subviews {
        let (mask, sub_frame) = view(sub, |v| (v.autoresizing, v.frame));
        if mask == 0 {
            continue;
        }
        let (x, w) = resize_axis(
            sub_frame.x,
            sub_frame.width,
            old.width,
            frame.width,
            mask & FLEX_LEFT != 0,
            mask & FLEX_WIDTH != 0,
            mask & FLEX_RIGHT != 0,
        );
        let (y, h) = resize_axis(
            sub_frame.y,
            sub_frame.height,
            old.height,
            frame.height,
            mask & FLEX_TOP != 0,
            mask & FLEX_HEIGHT != 0,
            mask & FLEX_BOTTOM != 0,
        );
        objc::send_f(m, sub, "setFrame:", &[], &[x, y, w, h])?;
    }
    Ok(())
}

/// Springs and struts along one axis: the change in the superview's length
/// is shared among the flexible parts in proportion to their current sizes.
pub(crate) fn resize_axis(
    pos: f64,
    len: f64,
    old: f64,
    new: f64,
    flex_lead: bool,
    flex_len: bool,
    flex_trail: bool,
) -> (f64, f64) {
    let delta = new - old;
    let trail = old - pos - len;
    let parts = [(flex_lead, pos), (flex_len, len), (flex_trail, trail)];
    let flexible: Vec<f64> = parts.iter().filter(|p| p.0).map(|p| p.1.max(0.0)).collect();
    if flexible.is_empty() {
        return (pos, len);
    }
    let total: f64 = flexible.iter().sum();
    let count = flexible.len() as f64;
    let share = |flex: bool, value: f64| {
        if !flex {
            0.0
        } else if total > 0.0 {
            delta * value.max(0.0) / total
        } else {
            delta / count
        }
    };
    (pos + share(flex_lead, pos), len + share(flex_len, len))
}

fn view_set_frame(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let frame = rect_arg(m, 0);
    set_frame(m, obj, frame)
}

fn view_bounds(m: &mut dyn Machine) -> Result<()> {
    let r = bounds(m.x(0));
    ret_rect(m, r)
}

fn view_set_bounds(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let b = rect_arg(m, 0);
    let frame = view(obj, |v| {
        v.bounds_origin = Point { x: b.x, y: b.y };
        // Changing the bounds size keeps the centre where it is.
        let cx = v.frame.x + v.frame.width / 2.0;
        let cy = v.frame.y + v.frame.height / 2.0;
        Rect::new(cx - b.width / 2.0, cy - b.height / 2.0, b.width, b.height)
    });
    set_frame(m, obj, frame)
}

fn view_center(m: &mut dyn Machine) -> Result<()> {
    let f = view(m.x(0), |v| v.frame);
    ret_point(
        m,
        Point {
            x: f.x + f.width / 2.0,
            y: f.y + f.height / 2.0,
        },
    )
}

fn view_set_center(m: &mut dyn Machine) -> Result<()> {
    let c = point_arg(m, 0);
    view(m.x(0), |v| {
        v.frame.x = c.x - v.frame.width / 2.0;
        v.frame.y = c.y - v.frame.height / 2.0;
    });
    Ok(())
}

fn view_superview(m: &mut dyn Machine) -> Result<()> {
    let v = view(m.x(0), |v| v.superview);
    ret(m, v)
}

/// Whether `obj` is `ancestor` or inside it.
pub(crate) fn is_descendant(obj: Id, ancestor: Id) -> bool {
    let mut v = obj;
    while v != 0 {
        if v == ancestor {
            return true;
        }
        if !objc::is_kind_of(v, "UIView") {
            return false;
        }
        v = view(v, |d| d.superview);
    }
    false
}

fn view_subviews(m: &mut dyn Machine) -> Result<()> {
    let subs = view(m.x(0), |v| v.subviews.clone());
    ret(m, foundation::array(&subs))
}

/// The window a view is in, if any.
pub fn window_of(mut obj: Id) -> Id {
    while obj != 0 {
        let (is_window, sup) = view(obj, |v| (v.window.is_some(), v.superview));
        if is_window {
            return obj;
        }
        obj = sup;
    }
    0
}

fn view_window(m: &mut dyn Machine) -> Result<()> {
    let w = window_of(m.x(0));
    ret(m, w)
}

fn view_background(m: &mut dyn Machine) -> Result<()> {
    let v = view(m.x(0), |v| v.background);
    ret(m, v)
}

fn view_set_background(m: &mut dyn Machine) -> Result<()> {
    let (obj, color) = (m.x(0), m.x(2));
    let old = view(obj, |v| store_strong(&mut v.background, color));
    objc::release(m, old)
}

fn view_alpha(m: &mut dyn Machine) -> Result<()> {
    let a = view(m.x(0), |v| v.alpha);
    ret_f(m, a)
}

fn view_set_alpha(m: &mut dyn Machine) -> Result<()> {
    let a = m.d(0).clamp(0.0, 1.0);
    view(m.x(0), |v| v.alpha = a);
    Ok(())
}

fn view_is_hidden(m: &mut dyn Machine) -> Result<()> {
    let h = view(m.x(0), |v| v.hidden);
    ret_bool(m, h)
}

fn view_set_hidden(m: &mut dyn Machine) -> Result<()> {
    let h = bool_arg(m, 2);
    view(m.x(0), |v| v.hidden = h);
    Ok(())
}

fn view_autoresizing(m: &mut dyn Machine) -> Result<()> {
    let a = view(m.x(0), |v| v.autoresizing);
    ret(m, a)
}

fn view_set_autoresizing(m: &mut dyn Machine) -> Result<()> {
    let a = m.x(2);
    view(m.x(0), |v| v.autoresizing = a);
    Ok(())
}

fn view_content_mode(m: &mut dyn Machine) -> Result<()> {
    let c = view(m.x(0), |v| v.content_mode);
    ret(m, c as u64)
}

fn view_set_content_mode(m: &mut dyn Machine) -> Result<()> {
    let c = m.x(2) as i64;
    view(m.x(0), |v| v.content_mode = c);
    Ok(())
}

fn view_translates(m: &mut dyn Machine) -> Result<()> {
    let t = view(m.x(0), |v| v.translates_autoresizing);
    ret_bool(m, t)
}

fn view_set_translates(m: &mut dyn Machine) -> Result<()> {
    let t = bool_arg(m, 2);
    super::autolayout::invalidate();
    view(m.x(0), |v| v.translates_autoresizing = t);
    Ok(())
}

fn view_clips(m: &mut dyn Machine) -> Result<()> {
    let c = view(m.x(0), |v| v.clips);
    ret_bool(m, c)
}

fn view_set_clips(m: &mut dyn Machine) -> Result<()> {
    let c = bool_arg(m, 2);
    view(m.x(0), |v| v.clips = c);
    Ok(())
}

/// A view's frame in screen coordinates.
pub fn frame_on_screen(obj: Id) -> Rect {
    let (frame, sup) = view(obj, |v| (v.frame, v.superview));
    if sup == 0 {
        return frame;
    }
    let parent = frame_on_screen(sup);
    let origin = view(sup, |v| v.bounds_origin);
    frame.offset(parent.x - origin.x, parent.y - origin.y)
}

/// Undoes `obj`'s transform on `p`, a point in its superview's
/// coordinates: where the point falls in the untransformed frame. The
/// transform applies about the frame's centre, its layer's default anchor.
pub(crate) fn untransform(obj: Id, p: Point) -> Point {
    let [a, b, c, d, tx, ty] = view_transform(obj);
    if [a, b, c, d, tx, ty] == [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] {
        return p;
    }
    let det = a * d - b * c;
    if det.abs() < 1e-12 {
        return p;
    }
    let f = view(obj, |v| v.frame);
    let (cx, cy) = (f.x + f.width / 2.0, f.y + f.height / 2.0);
    let (x, y) = (p.x - cx - tx, p.y - cy - ty);
    Point {
        x: cx + (d * x - c * y) / det,
        y: cy + (-b * x + a * y) / det,
    }
}

/// `p`, a point on the screen, in the untransformed coordinates of
/// `obj`'s superview chain: each transformed ancestor's transform undone,
/// outermost first.
pub(crate) fn screen_point_untransformed(obj: Id, p: Point) -> Point {
    let mut chain = Vec::new();
    let mut v = obj;
    while v != 0 {
        chain.push(v);
        v = view(v, |d| d.superview);
    }
    let mut p = p;
    for &v in chain.iter().rev() {
        if foundation::props::get(v, "_tset") == 0 {
            continue;
        }
        let sup = view(v, |d| d.superview);
        let o = bounds_origin_on_screen(sup);
        let local = untransform(
            v,
            Point {
                x: p.x - o.x,
                y: p.y - o.y,
            },
        );
        p = Point {
            x: local.x + o.x,
            y: local.y + o.y,
        };
    }
    p
}

/// Where a view's bounds coordinate (0, 0) lies on the screen; nil means
/// the window's (screen) coordinates.
pub(crate) fn bounds_origin_on_screen(obj: Id) -> Point {
    if obj == 0 {
        return Point { x: 0.0, y: 0.0 };
    }
    let f = frame_on_screen(obj);
    let o = view(obj, |v| v.bounds_origin);
    Point {
        x: f.x - o.x,
        y: f.y - o.y,
    }
}

/// `convertPoint:` / `convertRect:` `fromView:` (`to` false) or `toView:`.
fn convert_offset(obj: Id, other: Id, to: bool) -> (f64, f64) {
    let (a, b) = (bounds_origin_on_screen(obj), bounds_origin_on_screen(other));
    if to {
        (a.x - b.x, a.y - b.y)
    } else {
        (b.x - a.x, b.y - a.y)
    }
}

/// The view a `UICoordinateSpace` argument names: a view itself, or 0 (the
/// window, whose space is the screen's) for a screen's coordinate space.
fn coordinate_space_view(space: Id) -> Id {
    if space != 0 && objc::is_kind_of(space, "UIView") {
        space
    } else {
        0
    }
}

fn view_convert_point(m: &mut dyn Machine, to: bool) -> Result<()> {
    let (obj, other, p) = (
        m.x(0),
        coordinate_space_view(m.x(2)),
        super::point_arg(m, 0),
    );
    let (dx, dy) = convert_offset(obj, other, to);
    super::ret_point(
        m,
        Point {
            x: p.x + dx,
            y: p.y + dy,
        },
    )
}

fn view_convert_rect(m: &mut dyn Machine, to: bool) -> Result<()> {
    let (obj, other, r) = (m.x(0), coordinate_space_view(m.x(2)), super::rect_arg(m, 0));
    let (dx, dy) = convert_offset(obj, other, to);
    super::ret_rect(m, r.offset(dx, dy))
}

/// Keys of a view controller's insets from its container (a navigation
/// controller's bars) and of its `additionalSafeAreaInsets`, top, left,
/// bottom, right.
pub(crate) const CONTAINER_INSET_KEYS: [&str; 4] = [
    "_containerTop",
    "_containerLeft",
    "_containerBottom",
    "_containerRight",
];
pub(crate) const ADDITIONAL_INSET_KEYS: [&str; 4] = [
    "_additionalTop",
    "_additionalLeft",
    "_additionalBottom",
    "_additionalRight",
];

fn controller_insets(c: Id, keys: [&str; 4]) -> [f64; 4] {
    keys.map(|k| foundation::props::get_f64(c, k))
}

/// How far `r` (on screen) lies inside `f` from each edge, top, left,
/// bottom, right.
fn insets_within(f: Rect, r: Rect) -> [f64; 4] {
    [
        (r.y - f.y).clamp(0.0, f.height),
        (r.x - f.x).clamp(0.0, f.width),
        (f.max_y() - r.max_y()).clamp(0.0, f.height),
        (f.max_x() - r.max_x()).clamp(0.0, f.width),
    ]
}

/// The safe area of `obj` on screen: the screen less the device's insets,
/// narrowed at each view controller's view on the way down. A controller
/// takes the larger of what it inherits and what its container gives it
/// (a navigation bar or toolbar), then adds its additional insets.
fn safe_rect(obj: Id) -> Rect {
    let d = crate::env::device();
    let [top, left, bottom, right] = d.safe_area;
    let mut r = Rect {
        x: left,
        y: top,
        width: d.width - left - right,
        height: d.height - top - bottom,
    };
    let mut chain = Vec::new();
    let mut v = obj;
    while v != 0 {
        chain.push(v);
        v = view(v, |d| d.superview);
    }
    for v in chain.into_iter().rev() {
        let c = view(v, |d| d.view_controller);
        if c == 0 {
            continue;
        }
        let f = frame_on_screen(v);
        let mut i = insets_within(f, r);
        // A floating sheet keeps the screen's bottom safe area inside its
        // own bottom edge: its detent leaves that much out, and the sheet
        // adds it (Firefox's VPN sheet puts its button 33pt above the
        // sheet's bottom in the iOS 27.2 Simulator).
        if crate::foundation::props::get(v, "_sheetOf") != 0 && f.max_y() < d.height - 0.5 {
            i[2] = i[2].max(bottom);
        }
        let container = controller_insets(c, CONTAINER_INSET_KEYS);
        let extra = controller_insets(c, ADDITIONAL_INSET_KEYS);
        for n in 0..4 {
            i[n] = i[n].max(container[n]) + extra[n];
        }
        r = Rect {
            x: f.x + i[1],
            y: f.y + i[0],
            width: (f.width - i[1] - i[3]).max(0.0),
            height: (f.height - i[0] - i[2]).max(0.0),
        };
    }
    r
}

/// `obj`'s frame on screen, less any part outside its superview. A view
/// that pokes above its superview takes only the superview's own inset
/// there: in the iOS 27.2 Simulator a collection view pinned 116pt above a
/// controller's view (VLC's album page, under a 116pt navigation bar) has
/// a 116pt top safe area inset, not 232pt.
fn frame_within_superview(obj: Id) -> Rect {
    let f = frame_on_screen(obj);
    let sup = view(obj, |v| v.superview);
    if sup == 0 {
        return f;
    }
    let s = frame_on_screen(sup);
    let (x, y) = (f.x.max(s.x), f.y.max(s.y));
    let (max_x, max_y) = (f.max_x().min(s.max_x()), f.max_y().min(s.max_y()));
    if max_x < x || max_y < y {
        return f;
    }
    Rect::new(x, y, max_x - x, max_y - y)
}

fn view_safe_area_insets(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let insets = if window_of(obj) == 0 {
        [0.0; 4]
    } else {
        insets_within(frame_within_superview(obj), safe_rect(obj))
    };
    for (i, v) in insets.into_iter().enumerate() {
        m.set_d(i, v);
    }
    Ok(())
}

fn view_add_subview(m: &mut dyn Machine) -> Result<()> {
    let (obj, sub) = (m.x(0), m.x(2));
    add_subview(m, obj, sub)
}

pub(crate) fn add_subview(m: &mut dyn Machine, obj: Id, sub: Id) -> Result<()> {
    if sub == 0 || sub == obj {
        return Ok(());
    }
    let old_super = view(sub, |v| v.superview);
    if old_super == obj {
        // Already a subview: move it to the front. UIKit still lays the
        // superview out again: in the iOS 27.2 Simulator, adding a table
        // that is already a view's front-most subview calls the view's
        // layoutSubviews once on the next pass. Firefox's menu re-adds its
        // table on each reload and measures its height there.
        view(obj, |v| {
            v.subviews.retain(|&s| s != sub);
            v.subviews.push(sub);
            v.needs_layout = true;
        });
        return Ok(());
    }
    objc::retain(sub);
    if old_super != 0 {
        remove_from_superview(m, sub)?;
    }
    objc::send(m, sub, "willMoveToSuperview:", &[obj])?;
    view(obj, |v| {
        v.subviews.push(sub);
        v.needs_layout = true;
    });
    view(sub, |v| v.superview = obj);
    objc::send(m, sub, "didMoveToSuperview", &[])?;
    if window_of(obj) != 0 {
        objc::send(m, sub, "didMoveToWindow", &[])?;
    }
    Ok(())
}

pub(crate) fn remove_from_superview(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let sup = view(obj, |v| v.superview);
    if sup == 0 {
        return Ok(());
    }
    objc::send(m, obj, "willMoveToSuperview:", &[0])?;
    super::autolayout::view_removed(m, obj)?;
    view(sup, |v| {
        v.subviews.retain(|&s| s != obj);
        v.needs_layout = true;
    });
    view(obj, |v| v.superview = 0);
    objc::send(m, obj, "didMoveToSuperview", &[])?;
    objc::release(m, obj)
}

fn view_remove_from_superview(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    remove_from_superview(m, obj)
}

fn view_set_needs_layout(m: &mut dyn Machine) -> Result<()> {
    view(m.x(0), |v| v.needs_layout = true);
    Ok(())
}

fn view_layout_if_needed(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    layout(m, obj)
}

/// Lays out `obj` and its subviews. The outermost pass first gives the
/// views that use Auto Layout their frames, and solves again if the pass
/// moved what the constraints depend on.
pub(crate) fn layout(m: &mut dyn Machine, obj: Id) -> Result<()> {
    use super::autolayout;
    if !autolayout::enter() {
        // A layoutIfNeeded inside another view's layoutSubviews: as in
        // UIKit, constraints added or changed since the last solve take
        // effect first, so the caller can read the frames afterwards.
        let r = (|| {
            if autolayout::take_dirty() {
                autolayout::update(m, obj, true)?;
            }
            layout_tree(m, obj)
        })();
        autolayout::leave();
        return r;
    }
    let r = (|| {
        autolayout::update(m, obj, false)?;
        layout_tree(m, obj)?;
        if autolayout::take_dirty() {
            autolayout::update(m, obj, true)?;
            layout_tree(m, obj)?;
        }
        Ok(())
    })();
    autolayout::leave();
    r
}

/// Lays out `obj` and its subviews, top-down, where needed.
fn layout_tree(m: &mut dyn Machine, obj: Id) -> Result<()> {
    // A cell updates its configuration before it lays out.
    super::cellconfig::update_if_needed(m, obj)?;
    let (needed, controller) = view(obj, |v| {
        (std::mem::take(&mut v.needs_layout), v.view_controller)
    });
    if needed {
        if controller != 0 {
            objc::send(m, controller, "viewWillLayoutSubviews", &[])?;
        }
        objc::send(m, obj, "layoutSubviews", &[])?;
        if controller != 0 {
            objc::send(m, controller, "viewDidLayoutSubviews", &[])?;
        }
    }
    for sub in view(obj, |v| v.subviews.clone()) {
        layout_tree(m, sub)?;
    }
    Ok(())
}

fn view_set_needs_display(m: &mut dyn Machine) -> Result<()> {
    view(m.x(0), |v| v.needs_display = true);
    Ok(())
}

/// Whether `obj`'s class draws its own content.
fn draws_content(obj: Id) -> bool {
    let sel = objc::sel("drawRect:");
    let base = objc::lookup(view_class(), sel);
    let own = objc::lookup(objc::isa(obj), sel);
    own.is_some() && own != base
}

/// Asks a text field where its text goes (`textRectForBounds:`, which
/// subclasses override to pad the text) for drawing it, in its bounds.
fn store_text_rect(m: &mut dyn Machine, obj: Id, origin: Point, size: Size) -> Result<()> {
    objc::send_f(
        m,
        obj,
        "textRectForBounds:",
        &[],
        &[origin.x, origin.y, size.width, size.height],
    )?;
    let r = [m.d(0), m.d(1), m.d(2), m.d(3)];
    for (k, v) in ["_textX", "_textY", "_textW", "_textH"].iter().zip(r) {
        foundation::props::set_raw(obj, k, v.to_bits());
    }
    foundation::props::set_raw(obj, "_textSet", 1);
    Ok(())
}

/// Where a text field's text goes on the screen, for a field whose bounds
/// origin is at `rect`'s origin: what `textRectForBounds:` last returned,
/// or the whole field.
fn text_rect(obj: Id, rect: Rect) -> Rect {
    use foundation::props;
    if props::get(obj, "_textSet") == 0 {
        return rect;
    }
    let origin = view(obj, |v| v.bounds_origin);
    let r = Rect::new(
        props::get_f64(obj, "_textX"),
        props::get_f64(obj, "_textY"),
        props::get_f64(obj, "_textW"),
        props::get_f64(obj, "_textH"),
    );
    r.offset(rect.x - origin.x, rect.y - origin.y)
}

/// Calls `drawRect:` on the views under `obj` whose content is out of
/// date, as Core Animation displays layers before a frame is committed.
pub(crate) fn display(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let (hidden, frame, origin, needed, drawn) = view(obj, |v| {
        (
            v.hidden,
            v.frame,
            v.bounds_origin,
            v.needs_display,
            v.content.as_ref().map(|c| c.0),
        )
    });
    if hidden {
        return Ok(());
    }
    let size = Size {
        width: frame.width,
        height: frame.height,
    };
    if objc::is_kind_of(obj, "UITextField") {
        store_text_rect(m, obj, origin, size)?;
    }
    let stale = needed || drawn != Some(size);
    let gl = objc::is_kind_of(obj, "GLKView");
    if gl && stale && size.width > 0.0 && size.height > 0.0 {
        // A GLKView draws with OpenGL ES into its layer.
        view(obj, |v| {
            v.needs_display = false;
            v.content = Some((size, Vec::new()));
        });
        crate::opengles::display_glk_view(m, obj, drawn == Some(size))?;
    } else if !gl && stale && size.width > 0.0 && size.height > 0.0 && draws_content(obj) {
        view(obj, |v| v.needs_display = false);
        let scale = crate::env::device().scale;
        let ctx = crate::coregraphics::context::new_recording(size, scale);
        if origin.x != 0.0 || origin.y != 0.0 {
            crate::coregraphics::context::translate(ctx, -origin.x, -origin.y);
        }
        crate::coregraphics::context::push(ctx);
        let r = objc::send_f(
            m,
            obj,
            "drawRect:",
            &[],
            &[origin.x, origin.y, size.width, size.height],
        );
        crate::coregraphics::context::pop(m)?;
        let ops = crate::coregraphics::context::take_ops(ctx);
        objc::release(m, ctx)?;
        r?;
        view(obj, |v| v.content = Some((size, ops)));
    }
    // A control built from labels and image views brings them up to
    // date before they draw.
    super::parts::sync(m, obj)?;
    let subviews = view(obj, |v| v.subviews.clone());
    for sub in subviews {
        display(m, sub)?;
    }
    Ok(())
}

fn view_size_that_fits(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let size = if objc::is_kind_of(obj, "UILabel") {
        let limit = size_arg(m, 0);
        label_size(obj, limit)
    } else {
        view(obj, |v| Size {
            width: v.frame.width,
            height: v.frame.height,
        })
    };
    ret_size(m, size)
}

/// A label's natural size: its text on as many lines as it allows,
/// wrapped at `preferredMaxLayoutWidth` or, for a multi-line label without
/// one, at its current width, rounded up to the screen's pixels as UIKit
/// does (a 17pt line is 20.33pt tall at 3x).
fn label_intrinsic_size(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let lines = label_style(obj).lines;
    let preferred = foundation::props::get_f64(obj, "preferredMaxLayoutWidth");
    let width = if preferred > 0.0 {
        preferred
    } else if lines != 1 {
        view(obj, |v| v.frame.width)
    } else {
        0.0
    };
    let s = label_size(obj, Size { width, height: 0.0 });
    ret_size(m, s)
}

fn view_size_to_fit(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let f = view(obj, |v| v.frame);
    objc::send_f(m, obj, "sizeThatFits:", &[], &[f.width, f.height])?;
    let (w, h) = (m.d(0), m.d(1));
    set_frame(m, obj, Rect::new(f.x, f.y, w, h))
}

fn view_description(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let f = view(obj, |v| v.frame);
    let s = format!(
        "<{}: {obj:#x}; frame = ({} {}; {} {})>",
        objc::class_name(objc::isa(obj)),
        f.x,
        f.y,
        f.width,
        f.height
    );
    ret(m, foundation::string(&s))
}

// ---- UILabel ---------------------------------------------------------------

/// A label's plain text, if it has any.
pub(crate) fn label_string(obj: Id) -> Option<String> {
    let t = label(obj, |l| l.text);
    foundation::string_value(t)
}

fn label<R>(obj: Id, f: impl FnOnce(&mut LabelData) -> R) -> R {
    view(obj, |v| {
        f(v.label.get_or_insert(LabelData {
            text: 0,
            attributed: 0,
            font: 0,
            color: 0,
            alignment: 4,
            lines: 1,
        }))
    })
}

fn label_text(m: &mut dyn Machine) -> Result<()> {
    let t = label(m.x(0), |l| l.text);
    ret(m, t)
}

/// A label's natural size may have changed: Auto Layout solves again, and
/// a stack view holding it lays its items out again, as a label's
/// `invalidateIntrinsicContentSize` makes UIKit's do. A reused cell that
/// gets a longer title is not left at the old title's width.
fn label_size_changed(obj: Id) {
    super::autolayout::invalidate();
    let parent = view(obj, |v| {
        v.needs_layout = true;
        v.superview
    });
    if parent != 0 && objc::is_kind_of(parent, "UIStackView") {
        view(parent, |v| v.needs_layout = true);
    }
}

fn label_set_text(m: &mut dyn Machine) -> Result<()> {
    label_size_changed(m.x(0));
    let (obj, text) = (m.x(0), m.x(2));
    let copy = if text == 0 {
        0
    } else {
        objc::send(m, text, "copy", &[])?
    };
    let (old, old_attributed) = label(obj, |l| {
        (
            std::mem::replace(&mut l.text, copy),
            std::mem::replace(&mut l.attributed, 0),
        )
    });
    objc::release(m, old_attributed)?;
    objc::release(m, old)
}

fn label_attributed_text(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let (attributed, text) = label(obj, |l| (l.attributed, l.text));
    if attributed != 0 || text == 0 {
        return ret(m, attributed);
    }
    // Plain text reads back as an attributed string without attributes.
    let cls = objc::class_named("NSAttributedString").unwrap_or(0);
    let a = objc::send(m, cls, "alloc", &[])?;
    let a = objc::send(m, a, "initWithString:", &[text])?;
    ret(m, objc::autorelease(a))
}

/// `setAttributedText:`: the label shows the string's characters, each in
/// its run's foreground colour, underlined where its run says so, in the
/// label's font.
fn label_set_attributed_text(m: &mut dyn Machine) -> Result<()> {
    label_size_changed(m.x(0));
    let (obj, attributed) = (m.x(0), m.x(2));
    let (copy, text) = if attributed == 0 {
        (0, 0)
    } else {
        let copy = objc::send(m, attributed, "copy", &[])?;
        let chars = foundation::attributed::data(copy)
            .map(|d| String::from_utf16_lossy(&d.text))
            .unwrap_or_default();
        (copy, foundation::new_string(&chars))
    };
    let (old_text, old) = label(obj, |l| {
        (
            std::mem::replace(&mut l.text, text),
            std::mem::replace(&mut l.attributed, copy),
        )
    });
    objc::release(m, old_text)?;
    objc::release(m, old)?;
    // The label takes on the font and alignment its text starts with, as
    // UIKit's does: its `font` and `textAlignment` read them back.
    if copy == 0 || objc::send(m, copy, "length", &[])? == 0 {
        return Ok(());
    }
    let attribute = |m: &mut dyn Machine, key: &str| {
        let key = foundation::static_string(key);
        objc::send(m, copy, "attribute:atIndex:effectiveRange:", &[key, 0, 0])
    };
    let font = attribute(m, "NSFont")?;
    if font != 0 {
        let old = label(obj, |l| store_strong(&mut l.font, font));
        objc::release(m, old)?;
    }
    let paragraph = attribute(m, "NSParagraphStyle")?;
    if paragraph != 0 {
        let a = objc::send(m, paragraph, "alignment", &[])? as i64;
        label(obj, |l| l.alignment = a);
    }
    Ok(())
}

fn label_font(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let mut font = label(obj, |l| l.font);
    if font == 0 {
        font = style::new_font(style::DEFAULT_FONT_SIZE, style::WEIGHT_REGULAR);
        label(obj, |l| l.font = font);
    }
    ret(m, font)
}

fn label_set_font(m: &mut dyn Machine) -> Result<()> {
    label_size_changed(m.x(0));
    let (obj, font) = (m.x(0), m.x(2));
    let old = label(obj, |l| store_strong(&mut l.font, font));
    objc::release(m, old)?;
    restyle_attributed(m, obj, "NSFont", font)
}

/// Gives the whole of a label's attributed text one attribute (or takes it
/// away, for nil), as UIKit does when the label's font or colour is set.
fn restyle_attributed(m: &mut dyn Machine, obj: Id, key: &str, value: Id) -> Result<()> {
    let attributed = label(obj, |l| l.attributed);
    if attributed == 0 {
        return Ok(());
    }
    let copy = objc::send(m, attributed, "mutableCopy", &[])?;
    let len = objc::send(m, copy, "length", &[])?;
    let key = foundation::static_string(key);
    if value != 0 {
        objc::send(m, copy, "addAttribute:value:range:", &[key, value, 0, len])?;
    } else {
        objc::send(m, copy, "removeAttribute:range:", &[key, 0, len])?;
    }
    let old = label(obj, |l| std::mem::replace(&mut l.attributed, copy));
    objc::release(m, old)
}

fn label_text_color(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let mut color = label(obj, |l| l.color);
    if color == 0 {
        color = style::new_color(Color::rgba(0.0, 0.0, 0.0, 1.0));
        label(obj, |l| l.color = color);
    }
    ret(m, color)
}

fn label_set_text_color(m: &mut dyn Machine) -> Result<()> {
    let (obj, color) = (m.x(0), m.x(2));
    let old = label(obj, |l| store_strong(&mut l.color, color));
    objc::release(m, old)?;
    restyle_attributed(m, obj, "NSColor", color)
}

fn label_alignment(m: &mut dyn Machine) -> Result<()> {
    let a = label(m.x(0), |l| l.alignment);
    ret(m, a as u64)
}

fn label_set_alignment(m: &mut dyn Machine) -> Result<()> {
    let a = m.x(2) as i64;
    label(m.x(0), |l| l.alignment = a);
    Ok(())
}

fn label_lines(m: &mut dyn Machine) -> Result<()> {
    let n = label(m.x(0), |l| l.lines);
    ret(m, n as u64)
}

fn label_set_lines(m: &mut dyn Machine) -> Result<()> {
    label_size_changed(m.x(0));
    let n = m.x(2) as i64;
    label(m.x(0), |l| l.lines = n);
    Ok(())
}

struct LabelStyle {
    text: String,
    face: text::Face,
    size: f64,
    color: Color,
    alignment: i64,
    lines: usize,
    /// Attributed runs over `text`'s characters: `(start, end, colour,
    /// underlined)`, from an attributed string.
    runs: Vec<TextRun>,
    /// Extra space between lines (not after the last), from an attributed
    /// string's paragraph style.
    line_spacing: f64,
}

/// A run of attributed characters, `start..end`, with its own colour (if
/// it sets one) and whether it's underlined.
#[derive(Clone, Copy)]
struct TextRun {
    start: usize,
    end: usize,
    color: Option<Color>,
    underline: bool,
}

/// The runs of an attributed string over its characters (not UTF-16
/// units): `NSColor` (the foreground colour) and `NSUnderline`.
fn text_runs(attributed: Id) -> Vec<TextRun> {
    let Some(d) = foundation::attributed::data(attributed) else {
        return Vec::new();
    };
    // Character index of each UTF-16 unit.
    let mut char_at = Vec::with_capacity(d.text.len() + 1);
    let mut n = 0;
    for r in char::decode_utf16(d.text.iter().copied()) {
        let units = r.map_or(1, char::len_utf16);
        char_at.extend(std::iter::repeat_n(n, units));
        n += 1;
    }
    char_at.push(n);
    d.spans()
        .into_iter()
        .map(|(start, end, attrs)| {
            let mut run = TextRun {
                start: char_at[start.min(char_at.len() - 1)],
                end: char_at[end.min(char_at.len() - 1)],
                color: None,
                underline: false,
            };
            for (k, v) in foundation::collections::entries(attrs) {
                match foundation::string_value(k).as_deref() {
                    Some("NSColor") => run.color = style::color_value(v),
                    Some("NSUnderline") => {
                        run.underline =
                            foundation::value::number_value(v).is_some_and(|n| n.as_f64() != 0.0)
                    }
                    _ => {}
                }
            }
            run
        })
        .collect()
}

fn label_style(obj: Id) -> LabelStyle {
    let (text_obj, attributed, font, color, alignment, lines) = label(obj, |l| {
        (l.text, l.attributed, l.font, l.color, l.alignment, l.lines)
    });
    let (face, size) =
        style::font_value(font).unwrap_or((text::Face::REGULAR, style::DEFAULT_FONT_SIZE));
    LabelStyle {
        text: foundation::string_value(text_obj).unwrap_or_default(),
        face,
        size,
        color: style::color_value(color).unwrap_or(Color::rgba(0.0, 0.0, 0.0, 1.0)),
        alignment,
        lines: lines.max(0) as usize,
        runs: text_runs(attributed),
        line_spacing: line_spacing(attributed),
    }
}

/// The `lineSpacing` of the paragraph style an attributed string starts
/// with: UILabel lays its text out with one paragraph style.
pub(crate) fn line_spacing(attributed: Id) -> f64 {
    let Some(d) = foundation::attributed::data(attributed) else {
        return 0.0;
    };
    let Some((_, _, attrs)) = d.spans().into_iter().next() else {
        return 0.0;
    };
    foundation::collections::entries(attrs)
        .into_iter()
        .find(|&(k, _)| foundation::string_value(k).as_deref() == Some("NSParagraphStyle"))
        .map_or(0.0, |(_, ps)| {
            if ps == 0 {
                0.0
            } else {
                foundation::props::get_f64(ps, "lineSpacing").max(0.0)
            }
        })
}

/// A multi-line label's size when it wraps at `width` (0 for no limit),
/// or `None` for any other view or a label with a preferred wrap width.
/// Its intrinsic size wraps at its own frame's width, which a container
/// sizing it from that size would never widen.
pub(crate) fn wrapping_label_size(obj: Id, width: f64) -> Option<Size> {
    if !objc::is_kind_of(obj, "UILabel")
        || label_style(obj).lines == 1
        || foundation::props::get_f64(obj, "preferredMaxLayoutWidth") > 0.0
    {
        return None;
    }
    Some(label_size(obj, Size { width, height: 0.0 }))
}

fn label_size(obj: Id, limit: Size) -> Size {
    style_size(&label_style(obj), limit)
}

/// The size `s`'s text takes up within `limit`.
fn style_size(s: &LabelStyle, limit: Size) -> Size {
    if s.text.is_empty() {
        return Size::default();
    }
    let max_width = if limit.width > 0.0 {
        limit.width
    } else {
        f64::INFINITY
    };
    let mut size = text::measure_exact(s.face, s.size, &s.text, max_width, s.lines);
    if s.line_spacing > 0.0 {
        let line_height = text::line_metrics(s.face, s.size).line_height;
        let lines = (size.height / line_height).round().max(1.0);
        size.height = line_height * lines + s.line_spacing * (lines - 1.0);
    }
    // A label's size is rounded up to the screen's pixels, not to whole
    // points: two lines of 13pt text are 31.33pt tall at 3x in the iOS 27.2
    // Simulator (Firefox's private tab tray), where whole points made 32.
    let scale = crate::env::scale();
    let up = |v: f64| ((v * scale) - 1e-6).ceil() / scale;
    Size {
        width: up(size.width),
        height: up(size.height),
    }
}

/// Shortens a single line with a trailing ellipsis until it fits.
fn truncate(face: text::Face, size: f64, s: &str, width: f64) -> text::Line {
    let line = text::shape_line(face, size, s);
    if line.width <= width {
        return line;
    }
    let mut chars: Vec<char> = s.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate: String = chars.iter().collect::<String>() + "\u{2026}";
        let l = text::shape_line(face, size, &candidate);
        if l.width <= width {
            return l;
        }
    }
    text::shape_line(face, size, "")
}

/// Text drawing for a label whose bounds are at `rect` on screen. UILabel
/// centres its text vertically.
fn label_ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    text_ops(&label_style(obj), rect, alpha, clip, ops);
}

/// What a `UITextField` shows: its text, or its placeholder in a light
/// grey while it has none, on one line centred vertically. An attributed
/// text or placeholder draws in its runs' colours. Its text and editing
/// rects (React Native's padding) aren't applied yet.
fn text_field_ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let string_of = |name: &str| {
        let v = foundation::props::get(obj, name);
        foundation::string_value(v).filter(|t| !t.is_empty())
    };
    // The attributed form's text, and the string itself for its runs.
    let attributed = |name: &str| {
        let v = foundation::props::get(obj, name);
        foundation::attributed::data(v)
            .map(|d| String::from_utf16_lossy(&d.text))
            .filter(|t| !t.is_empty())
            .map(|t| (t, v))
    };
    let plain = |name: &str| string_of(name).map(|t| (t, 0));
    let ((text, runs_of), placeholder) =
        match attributed("attributedText").or_else(|| plain("text")) {
            Some(t) => (t, false),
            None => match attributed("attributedPlaceholder").or_else(|| plain("placeholder")) {
                Some(t) => (t, true),
                None => return,
            },
        };
    let (face, size) = style::font_value(foundation::props::get(obj, "font"))
        .unwrap_or((text::Face::REGULAR, style::DEFAULT_FONT_SIZE));
    let color = if placeholder {
        // UIKit's placeholder grey (systemGray3-like, 30% label colour).
        Color::rgba(0.235, 0.235, 0.263, 0.3)
    } else {
        style::color_value(foundation::props::get(obj, "textColor"))
            .unwrap_or(Color::rgba(0.0, 0.0, 0.0, 1.0))
    };
    let alignment = foundation::props::get(obj, "textAlignment") as i64;
    let s = LabelStyle {
        text,
        face,
        size,
        color,
        alignment,
        lines: 1,
        runs: text_runs(runs_of),
        line_spacing: 0.0,
    };
    text_ops(&s, text_rect(obj, rect), alpha, clip, ops);
}

/// What a `CATextLayer` in `rect` on screen draws: its `string` (plain or
/// attributed) from the top of its bounds, in `font` at `fontSize` and
/// `foregroundColor` (white by default), lined up by `alignmentMode`. It
/// wraps when `wrapped` is set, and otherwise shows one line, cut off with
/// an ellipsis unless `truncationMode` is `none`.
pub(crate) fn text_layer_ops(
    layer: Id,
    rect: Rect,
    alpha: f64,
    clip: Option<Rect>,
    ops: &mut Vec<DrawOp>,
) {
    let get = |k| foundation::props::get(layer, k);
    let string = get("string");
    if string == 0 {
        return;
    }
    let attributed = foundation::attributed::data(string);
    let text = match &attributed {
        Some(d) => String::from_utf16_lossy(&d.text),
        None => foundation::string_value(string).unwrap_or_default(),
    };
    if text.is_empty() {
        return;
    }
    let mut size = foundation::props::get_f64(layer, "fontSize");
    let mut face = style::font_value(get("font")).map_or(text::Face::REGULAR, |(f, _)| f);
    let mut color =
        style::any_color_value(get("foregroundColor")).unwrap_or(Color::rgba(1.0, 1.0, 1.0, 1.0));
    // An attributed string brings its own font and colour.
    if let Some((_, _, attrs)) = attributed
        .as_ref()
        .and_then(|d| d.spans().into_iter().next())
    {
        for (k, v) in foundation::collections::entries(attrs) {
            match foundation::string_value(k).as_deref() {
                Some("NSFont") => {
                    if let Some((f, s)) = style::font_value(v) {
                        (face, size) = (f, s);
                    }
                }
                Some("NSColor") => {
                    if let Some(c) = style::any_color_value(v) {
                        color = c;
                    }
                }
                _ => {}
            }
        }
    }
    let alignment = match foundation::string_value(get("alignmentMode")).as_deref() {
        Some("center") => ALIGN_CENTER,
        Some("right") => ALIGN_RIGHT,
        _ => 0,
    };
    let wrapped = get("wrapped") != 0;
    let truncates = foundation::string_value(get("truncationMode")).as_deref() != Some("none");
    let style = LabelStyle {
        text,
        face,
        size,
        color,
        alignment,
        lines: if wrapped { 0 } else { 1 },
        runs: text_runs(string),
        line_spacing: line_spacing(string),
    };
    let width = if wrapped || truncates {
        rect.width
    } else {
        f64::INFINITY
    };
    let height = style_size(
        &style,
        Size {
            width: if width.is_finite() { width } else { 0.0 },
            height: 0.0,
        },
    )
    .height;
    let at = Rect::new(
        rect.x,
        rect.y,
        if width.is_finite() { width } else { rect.width },
        height,
    );
    let clip = Some(clip.map_or(rect, |c| c.intersection(&rect).unwrap_or_default()));
    text_ops(&style, at, alpha, clip, ops);
}

fn text_ops(s: &LabelStyle, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    if s.text.is_empty() {
        return;
    }
    let lines = if s.lines == 1 {
        vec![truncate(s.face, s.size, &s.text, rect.width)]
    } else {
        text::wrap(s.face, s.size, &s.text, rect.width, s.lines)
    };
    let metrics = text::line_metrics(s.face, s.size);
    let pitch = metrics.line_height + s.line_spacing;
    let total = pitch * lines.len() as f64 - s.line_spacing;
    let top = rect.y + (rect.height - total) / 2.0;
    // Each glyph with its character index, where it ends and its face.
    let mut glyphs: Vec<(usize, Glyph, f64, text::Face)> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let x = match s.alignment {
            ALIGN_CENTER => rect.x + (rect.width - line.width) / 2.0,
            ALIGN_RIGHT => rect.max_x() - line.width,
            _ => rect.x,
        };
        let baseline = top + metrics.ascent + pitch * i as f64;
        let first = line.start;
        glyphs.extend(line.glyphs.iter().enumerate().map(|(k, g)| {
            (
                first + k,
                Glyph {
                    id: g.id,
                    x: x + g.x,
                    y: baseline,
                },
                x + g.x + advance_of(line, k),
                line.faces[k],
            )
        }));
    }
    if s.runs.is_empty() {
        // One text op per stretch of glyphs in one face.
        let mut k = 0;
        while k < glyphs.len() {
            let face = glyphs[k].3;
            let mut end = k + 1;
            while end < glyphs.len() && glyphs[end].3 == face {
                end += 1;
            }
            ops.push(DrawOp::Text {
                face,
                size: s.size,
                color: s.color.with_alpha_scaled(alpha),
                glyphs: glyphs[k..end].iter().map(|g| g.1).collect(),
                clip,
            });
            k = end;
        }
        return;
    }
    // Attributed text: one text op per stretch of glyphs in one colour and
    // face, and a line under each underlined stretch on each line.
    let style_of = |c: usize| {
        let run = s.runs.iter().find(|r| c >= r.start && c < r.end);
        (
            run.and_then(|r| r.color).unwrap_or(s.color),
            run.is_some_and(|r| r.underline),
        )
    };
    let mut k = 0;
    while k < glyphs.len() {
        let (color, _) = style_of(glyphs[k].0);
        let face = glyphs[k].3;
        let mut end = k + 1;
        while end < glyphs.len() && style_of(glyphs[end].0).0 == color && glyphs[end].3 == face {
            end += 1;
        }
        ops.push(DrawOp::Text {
            face,
            size: s.size,
            color: color.with_alpha_scaled(alpha),
            glyphs: glyphs[k..end].iter().map(|g| g.1).collect(),
            clip,
        });
        k = end;
    }
    let thickness = (s.size / 16.0).max(1.0);
    let mut k = 0;
    while k < glyphs.len() {
        let (color, underline) = style_of(glyphs[k].0);
        let mut end = k + 1;
        while end < glyphs.len()
            && glyphs[end].1.y == glyphs[k].1.y
            && style_of(glyphs[end].0) == (color, underline)
        {
            end += 1;
        }
        if underline {
            let (x0, y) = (glyphs[k].1.x, glyphs[k].1.y + thickness * 1.5);
            let x1 = glyphs[end - 1].2;
            ops.push(DrawOp::Path {
                path: crate::graphics::rounded_rect(Rect::new(x0, y, x1 - x0, thickness), [0.0; 4]),
                color: color.with_alpha_scaled(alpha),
                stroke: None,
                clip,
            });
        }
        k = end;
    }
}

/// Where glyph `k` of `line` ends, from its start: the next glyph's start,
/// or the line's end.
fn advance_of(line: &text::Line, k: usize) -> f64 {
    let next = line.glyphs.get(k + 1).map_or(line.width, |g| g.x);
    next - line.glyphs[k].x
}

// ---- Drawing ---------------------------------------------------------------

/// Appends the drawing for `obj` and its subviews, whose superview's
/// coordinate origin is at `origin` on screen.
/// What `obj` and its subviews draw, with the top left of `area` (in its
/// bounds) at the origin and nothing outside `area`.
pub(crate) fn snapshot_ops(obj: Id, area: Rect) -> Vec<DrawOp> {
    let (f, o) = view(obj, |v| (v.frame, v.bounds_origin));
    let mut ops = Vec::new();
    let origin = Point {
        x: -f.x - (area.x - o.x),
        y: -f.y - (area.y - o.y),
    };
    let clip = Rect::new(0.0, 0.0, area.width, area.height);
    draw(obj, origin, 1.0, Some(clip), &mut ops);
    ops
}

/// `drawViewHierarchyInRect:afterScreenUpdates:`: draws the view's
/// snapshot into the current context, scaled to `rect`.
fn view_draw_hierarchy(m: &mut dyn Machine) -> Result<()> {
    let (obj, after_updates) = (m.x(0), m.x(2) & 0xff != 0);
    let rect = super::rect_arg(m, 0);
    let ctx = crate::coregraphics::context::current();
    if ctx == 0 {
        return ret(m, 0);
    }
    // After screen updates, pending layout and drawing (a control's
    // labels and image views among it) happen first, as a frame would.
    if after_updates {
        layout(m, obj)?;
        display(m, obj)?;
    }
    let f = view(obj, |v| v.frame);
    let ops = snapshot_ops(
        obj,
        Rect::new(
            view(obj, |v| v.bounds_origin.x),
            view(obj, |v| v.bounds_origin.y),
            f.width,
            f.height,
        ),
    );
    let size = Size {
        width: f.width,
        height: f.height,
    };
    crate::coregraphics::context::with(ctx, |d| d.draw_ops(&ops, size, rect));
    ret(m, 1)
}

/// A new view (autoreleased) showing what `area` (in `obj`'s bounds) of
/// `obj` draws now.
fn snapshot_view(m: &mut dyn Machine, obj: Id, area: Rect) -> Result<Id> {
    let ops = snapshot_ops(obj, area);
    let v = objc::send(m, view_class(), "alloc", &[])?;
    let v = objc::send_f(
        m,
        v,
        "initWithFrame:",
        &[],
        &[0.0, 0.0, area.width, area.height],
    )?;
    let size = Size {
        width: area.width,
        height: area.height,
    };
    view(v, |d| d.content = Some((size, ops)));
    Ok(objc::autorelease(v))
}

pub(crate) fn draw(obj: Id, origin: Point, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let (frame, bounds_origin, background, own_alpha, hidden, clips, subviews, is_label, is_image) =
        view(obj, |v| {
            (
                v.frame,
                v.bounds_origin,
                v.background,
                v.alpha,
                v.hidden,
                v.clips,
                v.subviews.clone(),
                v.label.is_some(),
                v.image.is_some(),
            )
        });
    let alpha = alpha * own_alpha;
    if hidden || alpha <= 0.0 {
        return;
    }
    let rect = frame.offset(origin.x, origin.y);
    let layer = foundation::props::get(obj, "_layer");
    let transform = crate::quartzcore::layer::screen_transform(layer, rect);
    if let Some(matrix) = transform {
        ops.push(DrawOp::PushTransform { matrix });
    }
    // Its layer's mask (a shape, or a gradient of opacity such as the
    // edge fade of Firefox's tab tray selector) masks all it draws.
    let mask = if layer == 0 {
        None
    } else {
        crate::quartzcore::layer::mask_clip(layer, rect)
    };
    if let Some(op) = &mask {
        ops.push(op.clone());
    }
    // A glass or material view draws its dark fill under the dark
    // appearance.
    let dark_fill = if layer == 0 {
        0
    } else {
        foundation::props::get(layer, "_darkBackgroundColor")
    };
    let background = if dark_fill != 0 && super::traits::interface_style(obj) == super::traits::DARK
    {
        dark_fill
    } else {
        background
    };
    // A segmented control fills its capsule with its background colour
    // itself.
    let background = if objc::is_kind_of(obj, "UISegmentedControl") {
        0
    } else {
        background
    };
    crate::quartzcore::layer::draw_view_background(obj, rect, background, alpha, clip, ops);
    let clip = if clips {
        match clip {
            Some(c) => Some(c.intersection(&rect).unwrap_or_default()),
            None => Some(rect),
        }
    } else {
        clip
    };
    // Rounded corners clip the content and subviews too.
    let round = if clips {
        crate::quartzcore::layer::rounded_clip(foundation::props::get(obj, "_layer"), rect)
    } else {
        None
    };
    if let Some(path) = &round {
        ops.push(DrawOp::PushClip {
            path: path.clone(),
            even_odd: false,
        });
    }
    if let Some(content) = view(obj, |v| v.content.as_ref().map(|c| c.1.clone())) {
        let p = crate::graphics::Placement::translate(rect.x, rect.y);
        ops.extend(content.iter().map(|op| op.placed(&p, alpha, clip)));
    }
    if is_image {
        image::image_view_ops(obj, rect, alpha, clip, ops);
    }
    crate::webkit::web_view_ops(obj, rect, alpha, clip, ops);
    if is_label {
        label_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UISearchTextField") {
        // A capsule of the system fill, the magnifying glass, then the
        // text after it.
        // In the navigation bar the field sits on the bar's glass capsule:
        // no fill of its own, a label-coloured glass 14pt in, and its text
        // 40pt in (VLC's search in the iOS 27.2 Simulator).
        let in_bar = foundation::props::get(view(obj, |v| v.superview), "_inNavigationBar") != 0;
        let r = rect.height / 2.0;
        if !in_bar {
            ops.push(DrawOp::Path {
                path: crate::graphics::rounded_rect(rect, [r; 4]),
                color: super::searchbar::field_fill().with_alpha_scaled(alpha),
                stroke: None,
                clip,
            });
        }
        let icon = foundation::props::get(obj, "_searchIcon");
        let side = 16.0;
        let at = if in_bar {
            Rect::new(
                rect.x + 13.0,
                rect.y + (rect.height - side) / 2.0,
                side,
                side,
            )
        } else {
            Rect::new(
                rect.x + (super::searchbar::ICON_SPACE - side) / 2.0 + 2.0,
                rect.y + (rect.height - side) / 2.0,
                side,
                side,
            )
        };
        let icon_space = if in_bar {
            super::searchbar::BAR_ICON_SPACE
        } else {
            super::searchbar::ICON_SPACE
        };
        if icon != 0 {
            ops.extend(image::image_ops(icon, at).into_iter().map(|op| {
                op.placed(
                    &crate::graphics::Placement::translate(0.0, 0.0),
                    alpha,
                    clip,
                )
            }));
        } else {
            // A magnifying glass: a ring and its handle, in the
            // placeholder grey.
            let grey = if in_bar {
                Color::rgba(0.0, 0.0, 0.0, alpha)
            } else {
                Color::rgba(0.235, 0.235, 0.263, 0.6 * alpha)
            };
            let ring = Rect::new(at.x + 1.0, at.y + 1.0, 10.5, 10.5);
            ops.push(DrawOp::Path {
                path: crate::graphics::rounded_rect(ring, [ring.width / 2.0; 4]),
                color: grey,
                stroke: Some(crate::graphics::Stroke::solid(1.8)),
                clip,
            });
            ops.push(DrawOp::Path {
                path: vec![
                    crate::graphics::PathEl::MoveTo(Point {
                        x: ring.x + ring.width - 1.0,
                        y: ring.y + ring.height - 1.0,
                    }),
                    crate::graphics::PathEl::LineTo(Point {
                        x: at.x + side - 0.5,
                        y: at.y + side - 0.5,
                    }),
                ],
                color: grey,
                stroke: Some(crate::graphics::Stroke {
                    width: 1.8,
                    dash: None,
                    round_cap: true,
                }),
                clip,
            });
        }
        let inner = Rect::new(
            rect.x + icon_space,
            rect.y,
            (rect.width - icon_space - 8.0).max(0.0),
            rect.height,
        );
        text_field_ops(obj, inner, alpha, clip, ops);
    } else if objc::is_kind_of(obj, "UITextField") {
        text_field_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UITableView") {
        super::table::table_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UITableViewCell") {
        super::table::cell_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UISwitch") {
        super::controls::switch_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "_CeriseMenuView") {
        super::menu::ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "_CeriseBarGroupView") {
        super::toolbar::group_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "_CeriseBarItemView") {
        super::toolbar::item_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UITabBar") {
        super::tabbar::ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "_CeriseTabAccessoryView") {
        super::tabbar::accessory_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UISegmentedControl") {
        super::segmented::ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UIPageControl") {
        super::controls::page_control_ops(obj, rect, alpha, clip, ops);
    }
    if objc::is_kind_of(obj, "UISlider") {
        super::slider::slider_ops(obj, rect, alpha, clip, ops);
    }
    crate::mapkit::ops(obj, rect, alpha, clip, ops);
    if objc::is_kind_of(obj, "UIProgressView") {
        super::controls::progress_ops(obj, rect, alpha, clip, ops);
    }
    let inner = Point {
        x: rect.x - bounds_origin.x,
        y: rect.y - bounds_origin.y,
    };
    // Sublayers and subviews interleave as they were added: a layer added
    // after a subview draws over it.
    use crate::quartzcore::layer::{self as ca, Layered};
    let layer = crate::foundation::props::get(obj, "_layer");
    let order = if layer == 0 {
        subviews.into_iter().map(Layered::View).collect()
    } else {
        ca::layered(layer)
    };
    for e in order {
        match e {
            Layered::Layer(sub) => ca::draw_view_sublayer(sub, inner, alpha, clip, ops),
            Layered::View(sub) => draw(sub, inner, alpha, clip, ops),
        }
    }
    if round.is_some() {
        ops.push(DrawOp::PopClip);
    }
    if mask.is_some() {
        ops.push(DrawOp::PopClip);
    }
    if transform.is_some() {
        ops.push(DrawOp::PopTransform);
    }
}

/// Snapshot of `obj`'s subtree for automation.
pub(crate) fn snapshot(obj: Id, origin: Point) -> ViewNode {
    let (frame, bounds_origin, background, hidden, subviews, is_label, image) = view(obj, |v| {
        (
            v.frame,
            v.bounds_origin,
            v.background,
            v.hidden,
            v.subviews.clone(),
            v.label.is_some(),
            v.image,
        )
    });
    let rect = frame.offset(origin.x, origin.y);
    let inner = Point {
        x: rect.x - bounds_origin.x,
        y: rect.y - bounds_origin.y,
    };
    ViewNode {
        class: objc::class_name(objc::isa(obj)),
        frame: rect,
        background: style::color_value(background),
        text: is_label.then(|| label_style(obj).text),
        image: image.and_then(image::image_name),
        hidden,
        subviews: subviews.into_iter().map(|s| snapshot(s, inner)).collect(),
    }
}

// ---- UIWindow --------------------------------------------------------------

fn window<R>(obj: Id, f: impl FnOnce(&mut WindowData) -> R) -> R {
    view(obj, |v| f(v.window.get_or_insert_with(WindowData::default)))
}

pub fn window_scene(obj: Id) -> Id {
    window(obj, |w| w.scene)
}

fn window_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let b = style::screen_bounds();
    let v = objc::send_f(
        m,
        obj,
        "initWithFrame:",
        &[],
        &[b.x, b.y, b.width, b.height],
    )?;
    ret(m, v)
}

fn window_init_with_scene(m: &mut dyn Machine) -> Result<()> {
    let (obj, scene) = (m.x(0), m.x(2));
    let b = style::screen_bounds();
    // UIWindow's own initializer, not a subclass's: a Swift subclass that
    // only overrides init(windowScene:) traps in its inherited
    // init(frame:), and iOS never calls it.
    let window_cls = objc::class_named("UIWindow").unwrap_or_else(|| objc::isa(obj));
    let obj = objc::send_super(
        m,
        obj,
        window_cls,
        "initWithFrame:",
        &[],
        &[b.x, b.y, b.width, b.height],
    )?;
    if obj != 0 {
        set_window_scene(obj, scene);
    }
    ret(m, obj)
}

fn set_window_scene(obj: Id, scene: Id) {
    let old = window(obj, |w| std::mem::replace(&mut w.scene, scene));
    if old != 0 {
        crate::uikit::app::scene_remove_window(old, obj);
    }
    if scene != 0 {
        crate::uikit::app::scene_add_window(scene, obj);
        crate::uikit::app::sceneless_remove(obj);
    } else {
        crate::uikit::app::sceneless_add(obj);
    }
}

fn window_scene_imp(m: &mut dyn Machine) -> Result<()> {
    let s = window_scene(m.x(0));
    ret(m, s)
}

fn window_set_scene(m: &mut dyn Machine) -> Result<()> {
    set_window_scene(m.x(0), m.x(2));
    Ok(())
}

fn window_screen(m: &mut dyn Machine) -> Result<()> {
    ret(m, style::main_screen())
}

fn window_root(m: &mut dyn Machine) -> Result<()> {
    let r = window(m.x(0), |w| w.root);
    ret(m, r)
}

fn window_set_root(m: &mut dyn Machine) -> Result<()> {
    let (obj, controller) = (m.x(0), m.x(2));
    let old = window(obj, |w| store_strong(&mut w.root, controller));
    if old == controller {
        return objc::release(m, old);
    }
    if old != 0 {
        let old_view = vc(old, |c| c.view);
        if old_view != 0 {
            remove_from_superview(m, old_view)?;
        }
        objc::release(m, old)?;
    }
    if controller != 0 {
        install_root_view(m, obj, controller)?;
    }
    Ok(())
}

/// Loads the root view controller's view and puts it in the window,
/// filling it.
fn install_root_view(m: &mut dyn Machine, win: Id, controller: Id) -> Result<()> {
    let root_view = objc::send(m, controller, "view", &[])?;
    if root_view == 0 {
        return Ok(());
    }
    let b = bounds(win);
    view(root_view, |v| v.autoresizing = FLEX_WIDTH | FLEX_HEIGHT);
    set_frame(m, root_view, b)?;
    add_subview(m, win, root_view)
}

fn window_is_key(m: &mut dyn Machine) -> Result<()> {
    let k = window(m.x(0), |w| w.key);
    ret_bool(m, k)
}

fn make_key(obj: Id) {
    let scene = window(obj, |w| w.scene);
    if scene != 0 {
        for other in crate::uikit::app::scene_windows(scene) {
            window(other, |w| w.key = false);
        }
    }
    window(obj, |w| w.key = true);
}

fn window_make_key(m: &mut dyn Machine) -> Result<()> {
    make_key(m.x(0));
    Ok(())
}

fn window_make_key_and_visible(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    make_key(obj);
    view(obj, |v| v.hidden = false);
    Ok(())
}

/// A window leaves its scene when it goes away: the scene holds its
/// windows weakly, so one the app lets go of is no longer on screen.
fn window_dealloc(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    set_window_scene(obj, 0);
    crate::uikit::app::sceneless_remove(obj);
    // UIView's dealloc, as `[super dealloc]` from UIWindow.
    let cls = objc::class_named("UIView").expect("UIView");
    objc::send_super(m, obj, cls, "dealloc", &[], &[])?;
    Ok(())
}

fn window_window(m: &mut dyn Machine) -> Result<()> {
    let v = m.x(0);
    ret(m, v)
}

/// The root view controller of a window, if it has one.
pub fn window_root_controller(obj: Id) -> Id {
    window(obj, |w| w.root)
}

// ---- UIViewController ----------------------------------------------------

fn vc_init(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = objc::send(m, obj, "initWithNibName:bundle:", &[0, 0])?;
    ret(m, v)
}

fn vc_init_with_nib(m: &mut dyn Machine) -> Result<()> {
    let (obj, nib, bundle) = (m.x(0), m.x(2), m.x(3));
    vc(obj, |_| ());
    // The nib loads with the view, in -loadView.
    if nib != 0 {
        crate::foundation::props::set_object(m, obj, "nibName", nib)?;
        crate::foundation::props::set_object(m, obj, "nibBundle", bundle)?;
    }
    ret(m, obj)
}

/// `-[UIViewController view]`: loads the view on first use.
fn vc_view(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let v = load_view(m, obj)?;
    ret(m, v)
}

pub(crate) fn load_view(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let existing = vc(obj, |c| c.view);
    if existing != 0 {
        return Ok(existing);
    }
    objc::send(m, obj, "loadView", &[])?;
    let loaded = vc(obj, |c| c.view);
    if loaded == 0 {
        return Err(Trap::Crash(format!(
            "-[{} loadView] did not set the view",
            objc::class_name(objc::isa(obj))
        )));
    }
    objc::send(m, obj, "viewDidLoad", &[])?;
    // `viewDidLoad` may replace the view (VLC's player display controller
    // sets a view of its own there), which releases the loaded one.
    Ok(vc(obj, |c| c.view))
}

fn vc_set_view(m: &mut dyn Machine) -> Result<()> {
    let (obj, new) = (m.x(0), m.x(2));
    let old = vc(obj, |c| {
        c.controller = obj;
        store_strong(&mut c.view, new)
    });
    if new != 0 {
        view(new, |v| v.view_controller = obj);
    }
    if old != 0 && old != new {
        view(old, |v| v.view_controller = 0);
    }
    objc::release(m, old)
}

fn vc_view_if_loaded(m: &mut dyn Machine) -> Result<()> {
    let v = vc(m.x(0), |c| c.view);
    ret(m, v)
}

fn vc_is_view_loaded(m: &mut dyn Machine) -> Result<()> {
    let v = vc(m.x(0), |c| c.view) != 0;
    ret_bool(m, v)
}

fn vc_load_view(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    if super::nib::load_controller_view(m, obj)? && vc(obj, |c| c.view) != 0 {
        return Ok(());
    }
    let b = style::screen_bounds();
    let cls = view_class();
    let v = objc::send(m, cls, "alloc", &[])?;
    let v = objc::send_f(m, v, "initWithFrame:", &[], &[b.x, b.y, b.width, b.height])?;
    objc::send(m, obj, "setView:", &[v])?;
    objc::release(m, v)
}

fn vc_title(m: &mut dyn Machine) -> Result<()> {
    let t = vc(m.x(0), |c| c.title);
    ret(m, t)
}

fn vc_set_title(m: &mut dyn Machine) -> Result<()> {
    let (obj, title) = (m.x(0), m.x(2));
    let copy = if title == 0 {
        0
    } else {
        objc::send(m, title, "copy", &[])?
    };
    let old = vc(obj, |c| std::mem::replace(&mut c.title, copy));
    objc::release(m, old)?;
    // The controller's navigation item shows the same title.
    let item = objc::send(m, obj, "navigationItem", &[])?;
    if item != 0 {
        objc::send(m, item, "setTitle:", &[title])?;
    }
    Ok(())
}

/// Sends `viewWillAppear:` once, before the controller's first frame.
pub(crate) fn will_appear(m: &mut dyn Machine, controller: Id) -> Result<()> {
    if !vc(controller, |c| {
        std::mem::replace(&mut c.will_appear_sent, true)
    }) {
        objc::send(m, controller, "viewWillAppear:", &[0])?;
    }
    for c in vc(controller, |c| c.children.clone()) {
        will_appear(m, c)?;
    }
    Ok(())
}

/// Takes a controller that has appeared, and its children, off screen:
/// sends `viewWillDisappear:` and `viewDidDisappear:`, and lets them
/// appear again when they come back (Firefox records each homepage view
/// in `viewWillAppear:` as it is embedded again).
pub(crate) fn disappear(m: &mut dyn Machine, controller: Id) -> Result<()> {
    for c in vc(controller, |c| c.children.clone()) {
        disappear(m, c)?;
    }
    let appeared = vc(controller, |c| {
        let was = c.will_appear_sent;
        c.will_appear_sent = false;
        let did = std::mem::replace(&mut c.did_appear_sent, false);
        (was, did)
    });
    if appeared.0 {
        objc::send(m, controller, "viewWillDisappear:", &[0])?;
    }
    if appeared.1 {
        objc::send(m, controller, "viewDidDisappear:", &[0])?;
    }
    Ok(())
}

/// Sends `viewDidAppear:` once, after the controller's first frame.
pub(crate) fn did_appear(m: &mut dyn Machine, controller: Id) -> Result<()> {
    if !vc(controller, |c| {
        std::mem::replace(&mut c.did_appear_sent, true)
    }) {
        objc::send(m, controller, "viewDidAppear:", &[0])?;
    }
    for c in vc(controller, |c| c.children.clone()) {
        did_appear(m, c)?;
    }
    Ok(())
}

/// `-[UIViewController beginAppearanceTransition:animated:]`: a container
/// that manages its children's appearance tells a child it is about to
/// appear (`viewWillAppear:`) or disappear (`viewWillDisappear:`), and
/// `endAppearanceTransition` that it has. Each is sent once per change,
/// to the child and the children it has, as when cerise sends them.
fn begin_appearance_transition(m: &mut dyn Machine) -> Result<()> {
    let (obj, appearing, animated) = (m.x(0), super::bool_arg(m, 2), m.x(3) & 0xff);
    foundation::props::set_raw(obj, "_appearanceTransition", if appearing { 1 } else { 2 });
    begin_transition(m, obj, appearing, animated)
}

fn begin_transition(m: &mut dyn Machine, obj: Id, appearing: bool, animated: u64) -> Result<()> {
    let sent = vc(obj, |c| {
        let was = c.will_appear_sent;
        c.will_appear_sent = appearing;
        was
    });
    if appearing && !sent {
        objc::send(m, obj, "viewWillAppear:", &[animated])?;
    } else if !appearing && sent {
        objc::send(m, obj, "viewWillDisappear:", &[animated])?;
    }
    for c in vc(obj, |c| c.children.clone()) {
        begin_transition(m, c, appearing, animated)?;
    }
    Ok(())
}

fn end_appearance_transition(m: &mut dyn Machine) -> Result<()> {
    let obj = m.x(0);
    let pending = foundation::props::get(obj, "_appearanceTransition");
    foundation::props::set_raw(obj, "_appearanceTransition", 0);
    if pending != 0 {
        end_transition(m, obj, pending == 1)?;
    }
    Ok(())
}

fn end_transition(m: &mut dyn Machine, obj: Id, appearing: bool) -> Result<()> {
    let sent = vc(obj, |c| {
        std::mem::replace(&mut c.did_appear_sent, appearing)
    });
    if appearing && !sent {
        objc::send(m, obj, "viewDidAppear:", &[0])?;
    } else if !appearing && sent {
        objc::send(m, obj, "viewDidDisappear:", &[0])?;
    }
    for c in vc(obj, |c| c.children.clone()) {
        end_transition(m, c, appearing)?;
    }
    Ok(())
}

/// Moves `sub`, already a subview of `obj`, to the index `at` picks from
/// the other subviews (clamped).
fn reorder(obj: Id, sub: Id, at: impl FnOnce(&[Id]) -> usize) {
    view(obj, |v| {
        if let Some(p) = v.subviews.iter().position(|&s| s == sub) {
            v.subviews.remove(p);
            let i = at(&v.subviews).min(v.subviews.len());
            v.subviews.insert(i, sub);
        }
    });
}

/// `insertSubview:...`: adds `sub` like `addSubview:`, at the index `at`
/// picks.
fn insert_subview(
    m: &mut dyn Machine,
    obj: Id,
    sub: Id,
    at: impl FnOnce(&[Id]) -> usize,
) -> Result<()> {
    add_subview(m, obj, sub)?;
    reorder(obj, sub, at);
    Ok(())
}

/// The view itself or the first descendant, depth first, with `tag`.
fn find_tag(obj: Id, tag: u64) -> Id {
    if crate::foundation::props::get(obj, "tag") == tag {
        return obj;
    }
    let subs = view(obj, |v| v.subviews.clone());
    subs.into_iter()
        .map(|s| find_tag(s, tag))
        .find(|&f| f != 0)
        .unwrap_or(0)
}

fn view_with_tag(m: &mut dyn Machine) -> Result<()> {
    let v = find_tag(m.x(0), m.x(2));
    super::ret(m, v)
}

pub(crate) fn setup() {
    use objc::{add_method as im, define_class};
    let nsobject = foundation::nsobject();
    let responder = define_class("UIResponder", Some(nsobject), true);
    for (sel, f) in [
        ("nextResponder", responder_next as HostFn),
        ("canBecomeFirstResponder", no),
        ("canResignFirstResponder", yes),
    ] {
        im(responder, sel, f);
    }
    // A responder that can become first responder and takes key input
    // itself (`UIKeyInput`) gets the keyboard, as on iOS.
    im(responder, "becomeFirstResponder", |m| {
        let obj = m.x(0);
        if objc::send(m, obj, "canBecomeFirstResponder", &[])? & 1 == 0 {
            return ret(m, 0);
        }
        let insert = objc::sel("insertText:");
        if objc::responds_to(obj, insert) {
            super::textinput::begin_key_input(m, obj)?;
        }
        ret(m, 1)
    });
    im(responder, "resignFirstResponder", |m| {
        let obj = m.x(0);
        super::textinput::end_key_input(m, obj)?;
        ret(m, 1)
    });
    im(responder, "isFirstResponder", |m| {
        let v = super::textinput::is_key_input(m.x(0));
        ret(m, v as u64)
    });
    // Input views and accessories aren't drawn, so there's nothing to
    // reload: the keyboard follows the responder's traits as it comes up.
    im(responder, "reloadInputViews", |_| Ok(()));
    // What UIResponder declares for text input: no input views of its own,
    // and an assistant item (the shortcut bar above the keyboard) made on
    // first use.
    for sel in [
        "inputView",
        "inputAccessoryView",
        "inputViewController",
        "inputAccessoryViewController",
        "textInputContextIdentifier",
        "textInputMode",
        "keyCommands",
    ] {
        im(responder, sel, |m| ret(m, 0));
    }
    let assistant = objc::class_named("UITextInputAssistantItem")
        .unwrap_or_else(|| define_class("UITextInputAssistantItem", Some(nsobject), true));
    crate::foundation::props::copies(
        assistant,
        &["leadingBarButtonGroups", "trailingBarButtonGroups"],
    );
    crate::foundation::props::scalars(assistant, &[("allowsHidingShortcuts", 1)]);
    crate::foundation::props::objects(responder, &["_inputAssistantItem"]);
    im(responder, "inputAssistantItem", |m| {
        let obj = m.x(0);
        let mut item = crate::foundation::props::get(obj, "_inputAssistantItem");
        if item == 0 {
            let cls = objc::class_named("UITextInputAssistantItem").expect("assistant item");
            let alloc = objc::send(m, cls, "alloc", &[])?;
            item = objc::send(m, alloc, "init", &[])?;
            crate::foundation::props::set_object(m, obj, "_inputAssistantItem", item)?;
            objc::release(m, item)?;
        }
        ret(m, item)
    });
    // The undo manager up the responder chain; a window has one.
    im(responder, "undoManager", |m| {
        let obj = m.x(0);
        let next = objc::send(m, obj, "nextResponder", &[])?;
        let v = if next == 0 {
            0
        } else {
            objc::send(m, next, "undoManager", &[])?
        };
        ret(m, v)
    });
    // The activity a responder (or scene) advertises; UIKit asks it to
    // update its state, which a subclass does in `updateUserActivityState:`.
    // A responder can perform an action it implements, or else one its
    // next responder can.
    im(responder, "canPerformAction:withSender:", |m| {
        let (obj, action, sender) = (m.x(0), m.x(2), m.x(3));
        if objc::responds_to(obj, action) {
            return super::ret_bool(m, true);
        }
        let next = objc::send(m, obj, "nextResponder", &[])?;
        let can = next != 0
            && objc::send(m, next, "canPerformAction:withSender:", &[action, sender])? & 1 != 0;
        super::ret_bool(m, can)
    });
    // The first responder up the chain that can perform an action.
    im(responder, "targetForAction:withSender:", |m| {
        let (obj, action, sender) = (m.x(0), m.x(2), m.x(3));
        let mut r = obj;
        while r != 0 && !objc::responds_to(r, action) {
            r = objc::send(m, r, "nextResponder", &[])?;
        }
        let _ = sender;
        ret(m, r)
    });
    crate::foundation::props::objects(responder, &["userActivity"]);
    im(responder, "updateUserActivityState:", |_| Ok(()));
    im(responder, "restoreUserActivityState:", |_| Ok(()));

    let view_cls = define_class("UIView", Some(responder), true);
    crate::foundation::props::scalars(
        view_cls,
        &[
            ("tag", 0),
            ("isMultipleTouchEnabled", 0),
            ("isExclusiveTouch", 0),
        ],
    );
    crate::foundation::props::scalars(view_cls, &[("semanticContentAttribute", 0)]);
    // Layout direction from a semantic content attribute. The app runs
    // left to right (the trait collection's layout direction), so only
    // UISemanticContentAttributeForceRightToLeft (4) flips it.
    fn direction_for(attribute: u64, inherited: u64) -> u64 {
        match attribute {
            3 => 0,
            4 => 1,
            // Playback controls and spatial layouts never flip.
            1 | 2 => 0,
            _ => inherited,
        }
    }
    objc::add_class_method(
        view_cls,
        "userInterfaceLayoutDirectionForSemanticContentAttribute:",
        |m| {
            let a = m.x(2);
            super::ret(m, direction_for(a, 0))
        },
    );
    objc::add_class_method(
        view_cls,
        "userInterfaceLayoutDirectionForSemanticContentAttribute:relativeToLayoutDirection:",
        |m| {
            let (a, d) = (m.x(2), m.x(3));
            super::ret(m, direction_for(a, d))
        },
    );
    objc::add_method(view_cls, "effectiveUserInterfaceLayoutDirection", |m| {
        let a = crate::foundation::props::get(m.x(0), "semanticContentAttribute");
        super::ret(m, direction_for(a, 0))
    });
    objc::add_class_method(view_cls, "layerClass", |m| {
        let cls = objc::class_named("CALayer").unwrap_or(0);
        super::ret(m, cls)
    });
    for (sel, f) in [
        ("viewWithTag:", view_with_tag as HostFn),
        ("layer", |m| {
            let obj = m.x(0);
            let l = crate::quartzcore::layer::layer_of(m, obj)?;
            super::ret(m, l)
        }),
        ("setMultipleTouchEnabled:", |m| {
            let v = super::bool_arg(m, 2) as u64;
            crate::foundation::props::set_raw(m.x(0), "isMultipleTouchEnabled", v);
            Ok(())
        }),
        ("setExclusiveTouch:", |m| {
            let v = super::bool_arg(m, 2) as u64;
            crate::foundation::props::set_raw(m.x(0), "isExclusiveTouch", v);
            Ok(())
        }),
        ("insertSubview:atIndex:", |m| {
            let (obj, sub, i) = (m.x(0), m.x(2), m.x(3) as usize);
            insert_subview(m, obj, sub, |_| i)
        }),
        ("insertSubview:aboveSubview:", |m| {
            let (obj, sub, other) = (m.x(0), m.x(2), m.x(3));
            insert_subview(m, obj, sub, |l| {
                l.iter()
                    .position(|&s| s == other)
                    .map_or(l.len(), |p| p + 1)
            })
        }),
        ("insertSubview:belowSubview:", |m| {
            let (obj, sub, other) = (m.x(0), m.x(2), m.x(3));
            insert_subview(m, obj, sub, |l| {
                l.iter().position(|&s| s == other).unwrap_or(0)
            })
        }),
        ("bringSubviewToFront:", |m| {
            let (obj, sub) = (m.x(0), m.x(2));
            reorder(obj, sub, |l| l.len());
            Ok(())
        }),
        ("sendSubviewToBack:", |m| {
            let (obj, sub) = (m.x(0), m.x(2));
            reorder(obj, sub, |_| 0);
            Ok(())
        }),
        ("exchangeSubviewAtIndex:withSubviewAtIndex:", |m| {
            let (obj, a, b) = (m.x(0), m.x(2) as usize, m.x(3) as usize);
            view(obj, |v| {
                if a < v.subviews.len() && b < v.subviews.len() {
                    v.subviews.swap(a, b);
                }
            });
            Ok(())
        }),
        ("edgeInsetsForLayoutRegion:", view_safe_area_insets),
    ] {
        im(view_cls, sel, f);
    }
    for (sel, f) in [
        ("init", view_init as HostFn),
        ("initWithFrame:", view_init_with_frame),
        ("frame", view_frame),
        ("setFrame:", view_set_frame),
        ("bounds", view_bounds),
        ("setBounds:", view_set_bounds),
        ("center", view_center),
        ("setCenter:", view_set_center),
        ("superview", view_superview),
        ("subviews", view_subviews),
        ("isDescendantOfView:", |m| {
            let v = is_descendant(m.x(0), m.x(2));
            ret(m, v as u64)
        }),
        ("endEditing:", |m| {
            let (obj, force) = (m.x(0), m.x(2) & 0xff != 0);
            let v = super::textinput::end_editing_in(m, obj, force)?;
            ret(m, v as u64)
        }),
        ("window", view_window),
        ("backgroundColor", view_background),
        ("setBackgroundColor:", view_set_background),
        ("alpha", view_alpha),
        ("setAlpha:", view_set_alpha),
        ("isHidden", view_is_hidden),
        ("setHidden:", view_set_hidden),
        ("autoresizingMask", view_autoresizing),
        ("setAutoresizingMask:", view_set_autoresizing),
        ("contentMode", view_content_mode),
        ("setContentMode:", view_set_content_mode),
        ("translatesAutoresizingMaskIntoConstraints", view_translates),
        (
            "setTranslatesAutoresizingMaskIntoConstraints:",
            view_set_translates,
        ),
        ("autoresizesSubviews", |m| {
            let off = crate::foundation::props::get(m.x(0), "_noAutoresizing") != 0;
            ret_bool(m, !off)
        }),
        ("setAutoresizesSubviews:", |m| {
            let on = bool_arg(m, 2);
            crate::foundation::props::set_raw(m.x(0), "_noAutoresizing", (!on) as u64);
            Ok(())
        }),
        ("clipsToBounds", view_clips),
        ("setClipsToBounds:", view_set_clips),
        ("safeAreaInsets", view_safe_area_insets),
        ("safeAreaInsetsDidChange", nothing),
        ("addSubview:", view_add_subview),
        ("removeFromSuperview", view_remove_from_superview),
        ("willMoveToSuperview:", nothing),
        ("didMoveToSuperview", nothing),
        ("didMoveToWindow", nothing),
        ("setNeedsLayout", view_set_needs_layout),
        ("layoutIfNeeded", view_layout_if_needed),
        ("layoutSubviews", nothing),
        (
            "drawViewHierarchyInRect:afterScreenUpdates:",
            view_draw_hierarchy,
        ),
        ("snapshotViewAfterScreenUpdates:", |m| {
            let obj = m.x(0);
            let (f, o) = view(obj, |v| (v.frame, v.bounds_origin));
            let r = Rect::new(o.x, o.y, f.width, f.height);
            let v = snapshot_view(m, obj, r)?;
            ret(m, v)
        }),
        (
            "resizableSnapshotViewFromRect:afterScreenUpdates:withCapInsets:",
            |m| {
                let obj = m.x(0);
                let r = super::rect_arg(m, 0);
                let v = snapshot_view(m, obj, r)?;
                ret(m, v)
            },
        ),
        ("contentScaleFactor", |m| {
            let obj = m.x(0);
            let set = crate::foundation::props::get(obj, "_contentScaleFactor");
            let v = if set != 0 {
                f64::from_bits(set)
            } else if eagl_backed(m, obj)? {
                // An OpenGL ES layer draws at 1 until the app raises it;
                // every other view draws at the screen's scale.
                let l = crate::quartzcore::layer::layer_of(m, obj)?;
                crate::foundation::props::get_f64(l, "contentsScale").max(1.0)
            } else {
                crate::env::scale()
            };
            m.set_d(0, v);
            Ok(())
        }),
        ("setContentScaleFactor:", |m| {
            let (obj, v) = (m.x(0), m.d(0));
            if v > 0.0 {
                crate::foundation::props::set_raw(obj, "_contentScaleFactor", v.to_bits());
                let l = crate::quartzcore::layer::layer_of(m, obj)?;
                crate::foundation::props::set_raw(l, "contentsScale", v.to_bits());
            }
            Ok(())
        }),
        ("setNeedsDisplay", view_set_needs_display),
        ("setNeedsDisplayInRect:", view_set_needs_display),
        ("drawRect:", nothing),
        ("sizeThatFits:", view_size_that_fits),
        ("sizeToFit", view_size_to_fit),
        ("convertPoint:fromView:", |m| view_convert_point(m, false)),
        ("convertPoint:toView:", |m| view_convert_point(m, true)),
        ("convertRect:fromView:", |m| view_convert_rect(m, false)),
        ("convertRect:toView:", |m| view_convert_rect(m, true)),
        // UICoordinateSpace.
        ("convertPoint:fromCoordinateSpace:", |m| {
            view_convert_point(m, false)
        }),
        ("convertPoint:toCoordinateSpace:", |m| {
            view_convert_point(m, true)
        }),
        ("convertRect:fromCoordinateSpace:", |m| {
            view_convert_rect(m, false)
        }),
        ("convertRect:toCoordinateSpace:", |m| {
            view_convert_rect(m, true)
        }),
        // UIViewNoIntrinsicMetric in both dimensions.
        ("intrinsicContentSize", |m| {
            super::ret_size(
                m,
                Size {
                    width: -1.0,
                    height: -1.0,
                },
            )
        }),
        ("description", view_description),
    ] {
        im(view_cls, sel, f);
    }

    let label_cls = define_class("UILabel", Some(view_cls), true);
    for (sel, f) in [
        ("text", label_text as HostFn),
        ("setText:", label_set_text),
        ("attributedText", label_attributed_text),
        ("setAttributedText:", label_set_attributed_text),
        ("font", label_font),
        ("setFont:", label_set_font),
        ("textColor", label_text_color),
        ("setTextColor:", label_set_text_color),
        ("textAlignment", label_alignment),
        ("setTextAlignment:", label_set_alignment),
        ("numberOfLines", label_lines),
        ("setNumberOfLines:", label_set_lines),
        ("intrinsicContentSize", label_intrinsic_size),
        // The rectangle the text takes within `bounds`, at most `lines`
        // lines (0: the label's own limit), from the bounds' origin.
        ("textRectForBounds:limitedToNumberOfLines:", |m| {
            let obj = m.x(0);
            let b = super::rect_arg(m, 0);
            let lines = m.x(2) as usize;
            let mut style = label_style(obj);
            if lines > 0 {
                style.lines = lines;
            }
            let s = style_size(
                &style,
                Size {
                    width: b.width,
                    height: 0.0,
                },
            );
            super::ret_rect(
                m,
                Rect::new(
                    b.x,
                    b.y,
                    s.width.min(b.width),
                    s.height.min(b.height.max(s.height)),
                ),
            )
        }),
        ("drawTextInRect:", |_| Ok(())),
    ] {
        im(label_cls, sel, f);
    }
    // Kept for the app; labels draw with their text, font, colour,
    // alignment and line count. Defaults are UIKit's: truncating tail,
    // enabled, a shadow offset of (0, -1).
    {
        use crate::foundation::props;
        props::scalars(
            label_cls,
            &[
                ("lineBreakMode", 4),
                ("adjustsFontSizeToFitWidth", 0),
                ("allowsDefaultTighteningForTruncation", 0),
                ("baselineAdjustment", 0),
                ("isHighlighted", 0),
                ("isEnabled", 1),
                ("showsExpansionTextWhenTruncated", 0),
                ("lineBreakStrategy", 0),
                ("enablesMarqueeWhenAncestorFocused", 0),
            ],
        );
        props::doubles(
            label_cls,
            &[
                ("minimumScaleFactor", 0.0),
                ("minimumFontSize", 0.0),
                ("preferredMaxLayoutWidth", 0.0),
            ],
        );
        props::objects(label_cls, &["highlightedTextColor", "shadowColor"]);
        for (sel, f) in [
            ("setHighlighted:", super::bars::is_setter as HostFn),
            ("setEnabled:", super::bars::is_setter),
            ("shadowOffset", |m| {
                let obj = m.x(0);
                let set = props::get(obj, "_shadowSet") != 0;
                let (w, h) = if set {
                    (
                        props::get_f64(obj, "_shadowW"),
                        props::get_f64(obj, "_shadowH"),
                    )
                } else {
                    (0.0, -1.0)
                };
                ret_size(
                    m,
                    Size {
                        width: w,
                        height: h,
                    },
                )
            }),
            ("setShadowOffset:", |m| {
                let obj = m.x(0);
                props::set_raw(obj, "_shadowW", m.d(0).to_bits());
                props::set_raw(obj, "_shadowH", m.d(1).to_bits());
                props::set_raw(obj, "_shadowSet", 1);
                Ok(())
            }),
        ] {
            im(label_cls, sel, f);
        }
        // Scalar getters and setters, typed so key-value coding boxes and
        // unboxes them: MarqueeLabel copies a label's properties to its
        // sublabel with valueForKey: and setValue:forKeyPath:.
        for (cls, getter, setter, t) in [
            (label_cls, "lineBreakMode", "setLineBreakMode:", "q"),
            (
                label_cls,
                "baselineAdjustment",
                "setBaselineAdjustment:",
                "q",
            ),
            (label_cls, "numberOfLines", "setNumberOfLines:", "q"),
            (label_cls, "textAlignment", "setTextAlignment:", "q"),
            (
                label_cls,
                "adjustsFontSizeToFitWidth",
                "setAdjustsFontSizeToFitWidth:",
                "B",
            ),
            (label_cls, "isEnabled", "setEnabled:", "B"),
            (label_cls, "isHighlighted", "setHighlighted:", "B"),
            (
                label_cls,
                "minimumScaleFactor",
                "setMinimumScaleFactor:",
                "d",
            ),
            (label_cls, "minimumFontSize", "setMinimumFontSize:", "d"),
            (
                view_cls,
                "isUserInteractionEnabled",
                "setUserInteractionEnabled:",
                "B",
            ),
            (view_cls, "contentMode", "setContentMode:", "q"),
        ] {
            objc::set_types(cls, getter, &format!("{t}16@0:8"));
            objc::set_types(cls, setter, &format!("v20@0:8{t}16"));
        }
        objc::set_types(label_cls, "shadowOffset", "{CGSize=dd}16@0:8");
        objc::set_types(label_cls, "setShadowOffset:", "v32@0:8{CGSize=dd}16");
    }

    let window_cls = define_class("UIWindow", Some(view_cls), true);
    crate::foundation::props::objects(window_cls, &["_undoManager"]);
    im(window_cls, "undoManager", |m| {
        let obj = m.x(0);
        let mut u = crate::foundation::props::get(obj, "_undoManager");
        if u == 0 {
            let cls = objc::class_named("NSUndoManager").expect("NSUndoManager");
            let alloc = objc::send(m, cls, "alloc", &[])?;
            u = objc::send(m, alloc, "init", &[])?;
            crate::foundation::props::set_object(m, obj, "_undoManager", u)?;
            objc::release(m, u)?;
        }
        ret(m, u)
    });
    for (sel, f) in [
        ("init", window_init as HostFn),
        ("initWithWindowScene:", window_init_with_scene),
        ("windowScene", window_scene_imp),
        ("setWindowScene:", window_set_scene),
        ("screen", window_screen),
        ("rootViewController", window_root),
        ("setRootViewController:", window_set_root),
        ("isKeyWindow", window_is_key),
        ("makeKeyWindow", window_make_key),
        ("makeKeyAndVisible", window_make_key_and_visible),
        ("window", window_window),
        ("dealloc", window_dealloc),
        // UIWindowLevelNormal (0) unless set; higher levels draw on top.
        ("windowLevel", |m| {
            let level = window_level(m.x(0));
            super::ret_f(m, level)
        }),
        ("setWindowLevel:", |m| {
            let (obj, level) = (m.x(0), m.d(0));
            crate::foundation::props::set_raw(obj, "_windowLevel", level.to_bits());
            Ok(())
        }),
    ] {
        im(window_cls, sel, f);
    }

    let vc_cls = define_class("UIViewController", Some(responder), true);
    for (sel, f) in [
        ("init", vc_init as HostFn),
        ("initWithNibName:bundle:", vc_init_with_nib),
        ("view", vc_view),
        ("setView:", vc_set_view),
        ("viewIfLoaded", vc_view_if_loaded),
        ("loadViewIfNeeded", |m| {
            let obj = m.x(0);
            load_view(m, obj).map(drop)
        }),
        ("isViewLoaded", vc_is_view_loaded),
        ("loadView", vc_load_view),
        ("title", vc_title),
        ("setTitle:", vc_set_title),
        ("viewDidLoad", nothing),
        ("viewWillAppear:", nothing),
        ("viewDidAppear:", nothing),
        ("viewWillDisappear:", nothing),
        ("viewDidDisappear:", nothing),
        (
            "beginAppearanceTransition:animated:",
            begin_appearance_transition,
        ),
        ("endAppearanceTransition", end_appearance_transition),
        ("shouldAutomaticallyForwardAppearanceMethods", yes),
        ("viewWillLayoutSubviews", nothing),
        ("viewDidLayoutSubviews", nothing),
        // Updates the view's own constraints; subclasses add theirs and
        // call super last.
        ("updateViewConstraints", |m| {
            let v = vc(m.x(0), |c| c.view);
            if v != 0 {
                objc::send(m, v, "updateConstraints", &[])?;
            }
            Ok(())
        }),
    ] {
        im(vc_cls, sel, f);
    }

    CLASSES.with(|c| c.set(Some(Classes { view: view_cls })));
}

const TRANSFORM_KEYS: [&str; 6] = ["_ta", "_tb", "_tc", "_td", "_ttx", "_tty"];

/// Sets a view's affine transform, as `setTransform:` does.
pub(crate) fn set_view_transform(obj: Id, t: [f64; 6]) {
    for (k, v) in TRANSFORM_KEYS.iter().zip(t) {
        crate::foundation::props::set_raw(obj, k, v.to_bits());
    }
    crate::foundation::props::set_raw(obj, "_tset", 1);
}

/// A view's affine transform; the identity until one is set.
pub fn view_transform(obj: Id) -> [f64; 6] {
    if crate::foundation::props::get(obj, "_tset") == 0 {
        return [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    }
    TRANSFORM_KEYS.map(|k| crate::foundation::props::get_f64(obj, k))
}

/// Properties UIKit keeps on every view and view controller that the
/// runtime stores but doesn't act on yet: hover styles, opacity hints and
/// status bar appearance.
pub(crate) fn setup_extras() {
    use crate::foundation::props;
    use objc::add_method as im;
    let view_cls = view_class();
    props::objects(view_cls, &["hoverStyle"]);
    props::copies(view_cls, &["restorationIdentifier"]);
    if let Some(vc) = objc::class_named("UIViewController") {
        props::copies(vc, &["restorationIdentifier"]);
        props::objects(vc, &["restorationClass"]);
    }
    props::scalars(
        view_cls,
        &[("isOpaque", 1), ("clearsContextBeforeDrawing", 1)],
    );
    im(view_cls, "setOpaque:", |m| {
        props::set_raw(m.x(0), "isOpaque", super::bool_arg(m, 2) as u64);
        Ok(())
    });
    im(view_cls, "transform", |m| {
        let (obj, out) = (m.x(0), m.x(8));
        for (i, v) in view_transform(obj).iter().enumerate() {
            // SAFETY: the caller passes room for a CGAffineTransform in x8.
            unsafe { crate::mem::write(out + 8 * i as u64, *v) };
        }
        Ok(())
    });
    im(view_cls, "setTransform:", |m| {
        let (obj, p) = (m.x(0), m.x(2));
        for (i, k) in TRANSFORM_KEYS.iter().enumerate() {
            // SAFETY: the argument is a pointer to a CGAffineTransform.
            let v: f64 = unsafe { crate::mem::read(p + 8 * i as u64) };
            props::set_raw(obj, k, v.to_bits());
        }
        props::set_raw(obj, "_tset", 1);
        Ok(())
    });
    if let Some(vc) = objc::class_named("UIViewController") {
        for (sel, f) in [
            (
                "setNeedsStatusBarAppearanceUpdate",
                (|_: &mut dyn Machine| Ok(())) as HostFn,
            ),
            ("setNeedsUpdateOfHomeIndicatorAutoHidden", |_| Ok(())),
            ("setNeedsUpdateOfScreenEdgesDeferringSystemGestures", |_| {
                Ok(())
            }),
            ("preferredStatusBarStyle", |m| ret(m, 0)),
            ("prefersStatusBarHidden", |m| ret(m, 0)),
            ("preferredStatusBarUpdateAnimation", |m| ret(m, 1)),
            ("childViewControllerForStatusBarStyle", |m| ret(m, 0)),
            ("childViewControllerForStatusBarHidden", |m| ret(m, 0)),
            ("prefersHomeIndicatorAutoHidden", |m| ret(m, 0)),
            // iOS 27.1 vertical bars run down a regular-width window's edge.
            // A compact iPhone window never shows one, so there is nothing to
            // update and both preferences are Automatic.
            ("setNeedsUpdateOfVerticalBarConfiguration", |_| Ok(())),
            ("preferredVerticalBarBehavior", |m| ret(m, 0)),
            ("preferredVerticalBarCompressionBehavior", |m| ret(m, 0)),
        ] {
            im(vc, sel, f);
        }
    }
}

/// A window's `windowLevel`.
pub(crate) fn window_level(window: Id) -> f64 {
    f64::from_bits(crate::foundation::props::get(window, "_windowLevel"))
}

/// Whether `view`'s layer is an OpenGL ES layer.
fn eagl_backed(m: &mut dyn Machine, view: Id) -> Result<bool> {
    let Some(eagl) = objc::class_named("CAEAGLLayer") else {
        return Ok(false);
    };
    let layer_class = objc::send(m, objc::isa(view), "layerClass", &[])?;
    Ok(objc::is_subclass(layer_class, eagl))
}

#[cfg(test)]
mod tests {
    use super::resize_axis;

    #[test]
    fn wrapped_lines_start_after_the_space_they_break_at() {
        use crate::text::{wrap, Face};
        let text = "By continuing, you agree to the Firefox Terms of Use";
        let lines = wrap(Face::REGULAR, 12.0, text, 120.0, 0);
        assert!(lines.len() > 1);
        let chars: Vec<char> = text.chars().collect();
        for line in &lines {
            let start = line.start;
            // Each line's first glyph is the character it starts at.
            let first = crate::text::shape_line(Face::REGULAR, 12.0, &chars[start].to_string());
            assert_eq!(line.glyphs[0].id, first.glyphs[0].id);
        }
    }

    #[test]
    fn line_spacing_goes_between_lines_only() {
        use crate::graphics::{Color, Size};
        use crate::text::{line_metrics, Face};
        let style = |line_spacing| super::LabelStyle {
            text: "Firefox cares about your privacy. Read more in our Privacy Notice".into(),
            face: Face::REGULAR,
            size: 12.0,
            color: Color::rgba(0.0, 0.0, 0.0, 1.0),
            alignment: 0,
            lines: 0,
            runs: Vec::new(),
            line_spacing,
        };
        let limit = Size {
            width: 300.0,
            height: 0.0,
        };
        let plain = super::style_size(&style(0.0), limit);
        let spaced = super::style_size(&style(1.7), limit);
        let line_height = line_metrics(Face::REGULAR, 12.0).line_height;
        assert_eq!(plain.height, (2.0 * line_height).ceil());
        assert_eq!(spaced.height, (2.0 * line_height + 1.7).ceil());
    }

    #[test]
    fn flexible_width_takes_the_whole_change() {
        assert_eq!(
            resize_axis(10.0, 80.0, 100.0, 200.0, false, true, false),
            (10.0, 180.0)
        );
    }

    #[test]
    fn fixed_views_do_not_move() {
        assert_eq!(
            resize_axis(10.0, 80.0, 100.0, 200.0, false, false, false),
            (10.0, 80.0)
        );
    }

    #[test]
    fn flexible_margins_keep_a_view_centred() {
        let (x, w) = resize_axis(10.0, 80.0, 100.0, 200.0, true, false, true);
        assert_eq!((x, w), (60.0, 80.0));
    }
}
