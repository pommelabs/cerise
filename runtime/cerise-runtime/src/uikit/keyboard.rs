//! The software keyboard: the system shows it while a text field is being
//! edited, tells the app where it is through the keyboard notifications,
//! draws it over the app at the bottom of the screen, and types what is
//! tapped on it.
//!
//! It is the iOS 26 English (US) letters layout, drawn from its positions
//! and sizes in a Simulator screenshot of an iPhone 16 Pro (402 × 874
//! points) with the keyboard up, measured in points from the keyboard's
//! top. Other screen widths scale the keys across.

use cerise_abi::{Machine, Result};

use crate::foundation;
use crate::graphics::{Color, DrawOp, Glyph, PathEl, Point, Rect, Stroke};
use crate::objc::{self, Id};
use crate::text::{self, Face, Weight};

/// The keyboard's height, from its top edge to the bottom of the screen.
pub(crate) const HEIGHT: f64 = 301.33;
/// The width the key positions are measured on.
const DESIGN_WIDTH: f64 = 402.0;
/// The keyboard's top corners, and its bottom ones, which follow the
/// screen's.
const TOP_RADIUS: f64 = 27.0;
const BOTTOM_RADIUS: f64 = 62.0;
/// Where each row of keys starts below the keyboard's top, and how tall a
/// key is.
const ROWS: [f64; 4] = [25.33, 79.33, 133.33, 187.33];
const KEY_HEIGHT: f64 = 43.0;
const KEY_RADIUS: f64 = 7.0;
/// Letter keys: width and distance from one to the next.
const KEY_WIDTH: f64 = 32.4;
const PITCH: f64 = 39.47;
const MARGIN: f64 = 7.33;
/// The emoji and dictation buttons below the keys, from the keyboard's
/// top and the screen's sides.
const ICON_ROW: f64 = 261.2;
const ICON_SIDE: f64 = 42.5;
/// How long the keyboard takes to slide in or out, and its curve
/// (UIKit's private keyboard curve, 7), as the notifications say.
const DURATION: f64 = 0.25;
const CURVE: i64 = 7;

const PANEL: Color = rgb(223, 225, 231);
const EDGE: Color = rgb(202, 201, 206);
const KEY: Color = rgb(255, 255, 255);
const INK: Color = rgb(0, 0, 0);
const BLUE: Color = rgb(0, 122, 255);

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: r as f64 / 255.0,
        g: g as f64 / 255.0,
        b: b as f64 / 255.0,
        a: 1.0,
    }
}

/// How the keyboard looks for the field being edited.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Shown {
    /// `UIKeyboardType`: URL (3) and web search (10) keyboards have a full
    /// stop beside the space bar.
    keyboard_type: u64,
    /// `UIReturnKeyType`: anything but default (0) and next (4) is a blue
    /// key with an arrow.
    return_type: u64,
    /// The next letter is a capital.
    shift: bool,
}

crate::process_local! {
    static SHOWN: std::sync::Mutex<Option<Shown>> = std::sync::Mutex::new(None);
    /// Touches that began on the keyboard, which the app never sees.
    static TAKEN: std::sync::Mutex<Vec<u64>> = std::sync::Mutex::new(Vec::new());
}

fn shown() -> Option<Shown> {
    SHOWN.with(|s| *s.lock().unwrap())
}

fn set_shown(v: Option<Shown>) {
    SHOWN.with(|s| *s.lock().unwrap() = v);
}

/// Where the keyboard is on screen while it's up.
pub(crate) fn frame() -> Option<Rect> {
    shown()?;
    Some(on_screen())
}

fn on_screen() -> Rect {
    let d = crate::env::device();
    Rect::new(0.0, d.height - HEIGHT, d.width, HEIGHT)
}

fn off_screen() -> Rect {
    let d = crate::env::device();
    Rect::new(0.0, d.height, d.width, HEIGHT)
}

/// Brings the keyboard up for `field`, which has just begun editing, or
/// changes it to suit `field` if it is already up.
pub(crate) fn show(m: &mut dyn Machine, field: Id) -> Result<()> {
    // A trait from cerise's own fields, or from a responder that declares
    // UITextInputTraits itself.
    let get = |m: &mut dyn Machine, k: &str| -> Result<u64> {
        Ok(match objc::send_if_responds(m, field, k, &[])? {
            Some(v) if crate::foundation::props::get(field, k) == 0 => v,
            _ => crate::foundation::props::get(field, k),
        })
    };
    let autocaps = get(m, "autocapitalizationType")?;
    let keyboard_type = get(m, "keyboardType")?;
    let return_type = get(m, "returnKeyType")?;
    let empty = match objc::send_if_responds(m, field, "text", &[])? {
        Some(text) => foundation::string_value(text).is_none_or(|s| s.is_empty()),
        None => objc::send_if_responds(m, field, "hasText", &[])?.is_none_or(|v| v & 1 == 0),
    };
    let next = Shown {
        keyboard_type,
        return_type,
        shift: autocaps != 0 && empty,
    };
    let was = shown();
    set_shown(Some(next));
    if was.is_none() {
        post(m, false, off_screen(), on_screen())?;
    }
    Ok(())
}

/// Takes the keyboard down: nothing is being edited any more.
pub(crate) fn hide(m: &mut dyn Machine) -> Result<()> {
    if shown().is_none() {
        return Ok(());
    }
    set_shown(None);
    post(m, true, on_screen(), off_screen())
}

/// Posts the will and did notifications for the keyboard moving from
/// `from` to `to`, as it shows or hides.
fn post(m: &mut dyn Machine, hiding: bool, from: Rect, to: Rect) -> Result<()> {
    use foundation::value::{boolean, number, Number};
    let rect_value = |r: Rect| {
        let mut b = Vec::with_capacity(32);
        for v in [r.x, r.y, r.width, r.height] {
            b.extend(v.to_le_bytes());
        }
        objc::autorelease(foundation::value::new_value(
            &b,
            "{CGRect={CGPoint=dd}{CGSize=dd}}",
        ))
    };
    let key = foundation::static_string;
    let info = foundation::collections::dictionary(
        m,
        &[
            (key("UIKeyboardFrameBeginUserInfoKey"), rect_value(from)),
            (key("UIKeyboardFrameEndUserInfoKey"), rect_value(to)),
            (
                key("UIKeyboardAnimationDurationUserInfoKey"),
                number(Number::double(DURATION)),
            ),
            (
                key("UIKeyboardAnimationCurveUserInfoKey"),
                number(Number::int(CURVE)),
            ),
            (key("UIKeyboardIsLocalUserInfoKey"), boolean(true)),
        ],
    )?;
    let center = objc::class_named("NSNotificationCenter").unwrap_or(0);
    let center = objc::send(m, center, "defaultCenter", &[])?;
    let (will, did) = if hiding {
        (
            "UIKeyboardWillHideNotification",
            "UIKeyboardDidHideNotification",
        )
    } else {
        (
            "UIKeyboardWillShowNotification",
            "UIKeyboardDidShowNotification",
        )
    };
    for name in [
        "UIKeyboardWillChangeFrameNotification",
        will,
        "UIKeyboardDidChangeFrameNotification",
        did,
    ] {
        objc::send(
            m,
            center,
            "postNotificationName:object:userInfo:",
            &[key(name), 0, info],
        )?;
    }
    Ok(())
}

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Action {
    Letter(char),
    Shift,
    Delete,
    Numbers,
    Space,
    Stop,
    Return,
}

/// The keys for `s`, with their frames on a keyboard `width` points wide
/// whose top is at `top`.
fn keys(s: Shown, width: f64, top: f64) -> Vec<(Rect, Action)> {
    let sx = width / DESIGN_WIDTH;
    let key = |x: f64, w: f64, row: usize| Rect::new(x * sx, top + ROWS[row], w * sx, KEY_HEIGHT);
    let mut out = Vec::new();
    for (row, (letters, start)) in [
        ("qwertyuiop", MARGIN),
        ("asdfghjkl", 27.0),
        ("zxcvbnm", 66.33),
    ]
    .into_iter()
    .enumerate()
    {
        for (i, c) in letters.chars().enumerate() {
            out.push((
                key(start + PITCH * i as f64, KEY_WIDTH, row),
                Action::Letter(c),
            ));
        }
    }
    let side = 44.17;
    out.push((key(MARGIN, side, 2), Action::Shift));
    out.push((key(DESIGN_WIDTH - MARGIN - side, side, 2), Action::Delete));
    let numbers = 91.33;
    out.push((key(MARGIN, numbers, 3), Action::Numbers));
    let space_x = MARGIN + numbers + 7.33;
    if matches!(s.keyboard_type, 3 | 10) {
        out.push((key(space_x, 180.33, 3), Action::Space));
        out.push((key(293.67, KEY_WIDTH, 3), Action::Stop));
        out.push((key(333.0, DESIGN_WIDTH - MARGIN - 333.0, 3), Action::Return));
    } else {
        let ret_x = DESIGN_WIDTH - MARGIN - numbers;
        out.push((key(space_x, ret_x - 7.33 - space_x, 3), Action::Space));
        out.push((key(ret_x, numbers, 3), Action::Return));
    }
    out
}

/// Whether the return key is the blue, prominent kind.
fn blue_return(return_type: u64) -> bool {
    !matches!(return_type, 0 | 4)
}

/// The ops that draw the keyboard over a `width` × `height` screen, or
/// none while it is down.
pub(crate) fn ops(width: f64, height: f64) -> Vec<DrawOp> {
    let Some(s) = shown() else {
        return Vec::new();
    };
    let top = height - HEIGHT;
    let clip = Rect::new(0.0, top - 1.0, width, HEIGHT + 1.0);
    let mut out = Vec::new();
    let panel = Rect::new(0.0, top, width, HEIGHT);
    let outline = panel_path(panel);
    out.push(DrawOp::Path {
        path: outline.clone(),
        color: PANEL,
        stroke: None,
        clip: Some(clip),
    });
    out.push(DrawOp::Path {
        path: outline,
        color: EDGE,
        stroke: Some(Stroke {
            width: 0.67,
            dash: None,
            round_cap: false,
        }),
        clip: Some(clip),
    });
    for (r, action) in keys(s, width, top) {
        let blue = action == Action::Return && blue_return(s.return_type);
        let fill = if blue { BLUE } else { KEY };
        out.push(DrawOp::Path {
            path: rounded(r, KEY_RADIUS),
            color: fill,
            stroke: None,
            clip: Some(clip),
        });
        let c = Point {
            x: r.x + r.width / 2.0,
            y: r.y + r.height / 2.0,
        };
        match action {
            Action::Letter(ch) => {
                let t = if s.shift {
                    ch.to_ascii_uppercase().to_string()
                } else {
                    ch.to_string()
                };
                out.push(label(&t, 24.0, c.x, r.y + 27.8, INK, clip));
            }
            Action::Numbers => out.push(label("123", 19.0, c.x, r.y + 27.33, INK, clip)),
            Action::Stop => out.push(label(".", 24.0, c.x, r.y + 27.8, INK, clip)),
            Action::Space => {}
            Action::Shift => out.push(stroke(shift_path(c, s.shift), INK, 1.5, clip)),
            Action::Delete => {
                let (body, cross) = delete_paths(c);
                out.push(stroke(body, INK, 1.5, clip));
                out.push(stroke(cross, INK, 1.5, clip));
            }
            Action::Return if blue => {
                out.push(stroke(arrow_path(c), KEY, 1.67, clip));
            }
            Action::Return => {
                out.push(stroke(return_path(c), INK, 1.67, clip));
            }
        }
    }
    let row = top + ICON_ROW;
    let sx = width / DESIGN_WIDTH;
    out.extend(emoji_ops(
        Point {
            x: ICON_SIDE * sx,
            y: row + 1.3,
        },
        clip,
    ));
    out.extend(mic_ops(
        Point {
            x: width - ICON_SIDE * sx - 0.33,
            y: row,
        },
        clip,
    ));
    out
}

/// The keyboard's outline: round top corners and the screen's round
/// bottom ones.
fn panel_path(r: Rect) -> Vec<PathEl> {
    let k = 0.552_284_75;
    let (t, b) = (TOP_RADIUS, BOTTOM_RADIUS);
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.width, r.y + r.height);
    let p = |x, y| Point { x, y };
    vec![
        PathEl::MoveTo(p(x0 + t, y0)),
        PathEl::LineTo(p(x1 - t, y0)),
        PathEl::CubicTo(p(x1 - t + k * t, y0), p(x1, y0 + t - k * t), p(x1, y0 + t)),
        PathEl::LineTo(p(x1, y1 - b)),
        PathEl::CubicTo(p(x1, y1 - b + k * b), p(x1 - b + k * b, y1), p(x1 - b, y1)),
        PathEl::LineTo(p(x0 + b, y1)),
        PathEl::CubicTo(p(x0 + b - k * b, y1), p(x0, y1 - b + k * b), p(x0, y1 - b)),
        PathEl::LineTo(p(x0, y0 + t)),
        PathEl::CubicTo(p(x0, y0 + t - k * t), p(x0 + t - k * t, y0), p(x0 + t, y0)),
        PathEl::Close,
    ]
}

fn rounded(r: Rect, radius: f64) -> Vec<PathEl> {
    let k = 0.552_284_75 * radius;
    let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.width, r.y + r.height);
    let p = |x, y| Point { x, y };
    vec![
        PathEl::MoveTo(p(x0 + radius, y0)),
        PathEl::LineTo(p(x1 - radius, y0)),
        PathEl::CubicTo(
            p(x1 - radius + k, y0),
            p(x1, y0 + radius - k),
            p(x1, y0 + radius),
        ),
        PathEl::LineTo(p(x1, y1 - radius)),
        PathEl::CubicTo(
            p(x1, y1 - radius + k),
            p(x1 - radius + k, y1),
            p(x1 - radius, y1),
        ),
        PathEl::LineTo(p(x0 + radius, y1)),
        PathEl::CubicTo(
            p(x0 + radius - k, y1),
            p(x0, y1 - radius + k),
            p(x0, y1 - radius),
        ),
        PathEl::LineTo(p(x0, y0 + radius)),
        PathEl::CubicTo(
            p(x0, y0 + radius - k),
            p(x0 + radius - k, y0),
            p(x0 + radius, y0),
        ),
        PathEl::Close,
    ]
}

/// An ellipse centred on `c` with radii `rx` and `ry`.
fn ellipse(c: Point, rx: f64, ry: f64) -> Vec<PathEl> {
    let (kx, ky) = (0.552_284_75 * rx, 0.552_284_75 * ry);
    let p = |x, y| Point { x, y };
    vec![
        PathEl::MoveTo(p(c.x + rx, c.y)),
        PathEl::CubicTo(
            p(c.x + rx, c.y + ky),
            p(c.x + kx, c.y + ry),
            p(c.x, c.y + ry),
        ),
        PathEl::CubicTo(
            p(c.x - kx, c.y + ry),
            p(c.x - rx, c.y + ky),
            p(c.x - rx, c.y),
        ),
        PathEl::CubicTo(
            p(c.x - rx, c.y - ky),
            p(c.x - kx, c.y - ry),
            p(c.x, c.y - ry),
        ),
        PathEl::CubicTo(
            p(c.x + kx, c.y - ry),
            p(c.x + rx, c.y - ky),
            p(c.x + rx, c.y),
        ),
        PathEl::Close,
    ]
}

/// `text` in the system font, centred on `cx` with its baseline at `base`.
fn label(text: &str, size: f64, cx: f64, base: f64, color: Color, clip: Rect) -> DrawOp {
    let face = Face::system(Weight::Regular, size);
    let line = text::shape_line(face, size, text);
    let x = cx - line.width / 2.0;
    DrawOp::Text {
        face,
        size,
        color,
        glyphs: line
            .glyphs
            .iter()
            .map(|g| Glyph {
                id: g.id,
                x: g.x + x,
                y: base,
            })
            .collect(),
        clip: Some(clip),
    }
}

fn stroke(path: Vec<PathEl>, color: Color, width: f64, clip: Rect) -> DrawOp {
    DrawOp::Path {
        path,
        color,
        stroke: Some(Stroke {
            width,
            dash: None,
            round_cap: true,
        }),
        clip: Some(clip),
    }
}

fn fill(path: Vec<PathEl>, color: Color, clip: Rect) -> DrawOp {
    DrawOp::Path {
        path,
        color,
        stroke: None,
        clip: Some(clip),
    }
}

/// The shift key's arrow: an outlined arrow pointing up, 20 × 17 points.
/// Filled while shift is on.
fn shift_path(c: Point, _on: bool) -> Vec<PathEl> {
    let p = |x: f64, y: f64| Point {
        x: c.x + x,
        y: c.y + y,
    };
    vec![
        PathEl::MoveTo(p(0.0, -7.6)),
        PathEl::LineTo(p(9.2, 1.2)),
        PathEl::LineTo(p(4.1, 1.2)),
        PathEl::LineTo(p(4.1, 7.6)),
        PathEl::LineTo(p(-4.1, 7.6)),
        PathEl::LineTo(p(-4.1, 1.2)),
        PathEl::LineTo(p(-9.2, 1.2)),
        PathEl::Close,
    ]
}

/// The delete key's outline (a tag pointing left) and the cross in it.
fn delete_paths(c: Point) -> (Vec<PathEl>, Vec<PathEl>) {
    let p = |x: f64, y: f64| Point {
        x: c.x + x,
        y: c.y + y,
    };
    let body = vec![
        PathEl::MoveTo(p(-9.4, 0.0)),
        PathEl::LineTo(p(-3.4, -7.75)),
        PathEl::LineTo(p(7.4, -7.75)),
        PathEl::QuadTo(p(9.4, -7.75), p(9.4, -5.75)),
        PathEl::LineTo(p(9.4, 5.75)),
        PathEl::QuadTo(p(9.4, 7.75), p(7.4, 7.75)),
        PathEl::LineTo(p(-3.4, 7.75)),
        PathEl::Close,
    ];
    let (x, d) = (2.5, 3.2);
    let cross = vec![
        PathEl::MoveTo(p(x - d, -d)),
        PathEl::LineTo(p(x + d, d)),
        PathEl::MoveTo(p(x + d, -d)),
        PathEl::LineTo(p(x - d, d)),
    ];
    (body, cross)
}

/// The blue return key's arrow, pointing right, 17 × 14 points.
fn arrow_path(c: Point) -> Vec<PathEl> {
    let p = |x: f64, y: f64| Point {
        x: c.x + x,
        y: c.y + y,
    };
    vec![
        PathEl::MoveTo(p(-7.8, -1.7)),
        PathEl::LineTo(p(7.8, -1.7)),
        PathEl::MoveTo(p(1.6, -7.7)),
        PathEl::LineTo(p(7.8, -1.7)),
        PathEl::LineTo(p(1.6, 4.3)),
    ]
}

/// The plain return key's glyph: a line down then left, ending in an
/// arrow head.
fn return_path(c: Point) -> Vec<PathEl> {
    let p = |x: f64, y: f64| Point {
        x: c.x + x,
        y: c.y + y,
    };
    vec![
        PathEl::MoveTo(p(8.0, -7.0)),
        PathEl::LineTo(p(8.0, 2.0)),
        PathEl::LineTo(p(-8.0, 2.0)),
        PathEl::MoveTo(p(-3.5, -2.5)),
        PathEl::LineTo(p(-8.0, 2.0)),
        PathEl::LineTo(p(-3.5, 6.5)),
    ]
}

/// The emoji button: a grinning face 26.7 points across, centred on `c`.
fn emoji_ops(c: Point, clip: Rect) -> Vec<DrawOp> {
    let p = |x: f64, y: f64| Point {
        x: c.x + x,
        y: c.y + y,
    };
    let mut out = vec![stroke(ellipse(c, 12.3, 12.3), INK, 2.0, clip)];
    for x in [-3.75, 3.75] {
        out.push(fill(ellipse(p(x, -3.0), 1.5, 2.0), INK, clip));
    }
    // The open mouth: a gently sagging top and a round bottom.
    let mouth = vec![
        PathEl::MoveTo(p(-8.6, 1.4)),
        PathEl::QuadTo(p(0.0, 3.6), p(8.6, 1.4)),
        PathEl::CubicTo(p(8.0, 6.8), p(4.4, 8.4), p(0.0, 8.4)),
        PathEl::CubicTo(p(-4.4, 8.4), p(-8.0, 6.8), p(-8.6, 1.4)),
        PathEl::Close,
    ];
    out.push(fill(mouth.clone(), INK, clip));
    // The teeth: a white band under the top lip.
    let teeth = vec![
        PathEl::MoveTo(p(-6.8, 3.2)),
        PathEl::QuadTo(p(0.0, 5.0), p(6.8, 3.2)),
        PathEl::QuadTo(p(6.5, 4.6), p(5.8, 5.0)),
        PathEl::QuadTo(p(0.0, 6.4), p(-5.8, 5.0)),
        PathEl::QuadTo(p(-6.5, 4.6), p(-6.8, 3.2)),
        PathEl::Close,
    ];
    out.push(fill(teeth, KEY, clip));
    out.push(stroke(mouth, INK, 1.0, clip));
    out
}

/// The dictation button: a microphone 18.7 × 28 points, centred on `c`.
fn mic_ops(c: Point, clip: Rect) -> Vec<DrawOp> {
    let p = |x: f64, y: f64| Point {
        x: c.x + x,
        y: c.y + y,
    };
    let body = rounded(Rect::new(c.x - 3.15, c.y - 14.25, 6.3, 15.1), 3.15);
    let k = 0.552_284_75 * 8.2;
    let holder = vec![
        PathEl::MoveTo(p(-8.2, -3.8)),
        PathEl::LineTo(p(-8.2, -1.2)),
        PathEl::CubicTo(p(-8.2, -1.2 + k), p(-k, 7.0), p(0.0, 7.0)),
        PathEl::CubicTo(p(k, 7.0), p(8.2, -1.2 + k), p(8.2, -1.2)),
        PathEl::LineTo(p(8.2, -3.8)),
        PathEl::MoveTo(p(0.0, 7.0)),
        PathEl::LineTo(p(0.0, 12.8)),
        PathEl::MoveTo(p(-5.7, 12.8)),
        PathEl::LineTo(p(5.7, 12.8)),
    ];
    vec![stroke(body, INK, 2.0, clip), stroke(holder, INK, 2.0, clip)]
}

/// Whether the touch `id` at `p` is the keyboard's: one that begins on
/// it while it's up, and every later phase of it. A tap on a key types it
/// when the finger lifts.
pub(crate) fn take_touch(m: &mut dyn Machine, t: &crate::env::Touch) -> Result<bool> {
    use crate::env::TouchPhase;
    let p = Point { x: t.x, y: t.y };
    let taken = TAKEN.with(|l| l.lock().unwrap().contains(&t.id));
    match t.phase {
        TouchPhase::Began => {
            let Some(f) = frame() else {
                return Ok(false);
            };
            if p.y < f.y || (p.y < f.y + TOP_RADIUS && outside_top_corner(p, f)) {
                return Ok(false);
            }
            TAKEN.with(|l| l.lock().unwrap().push(t.id));
            Ok(true)
        }
        TouchPhase::Moved => Ok(taken),
        TouchPhase::Ended | TouchPhase::Cancelled => {
            if !taken {
                return Ok(false);
            }
            TAKEN.with(|l| l.lock().unwrap().retain(|&i| i != t.id));
            if t.phase == TouchPhase::Ended {
                press(m, p)?;
            }
            Ok(true)
        }
    }
}

fn outside_top_corner(p: Point, f: Rect) -> bool {
    let r = TOP_RADIUS;
    let cy = f.y + r;
    let cx = if p.x < f.x + r {
        f.x + r
    } else if p.x > f.x + f.width - r {
        f.x + f.width - r
    } else {
        return false;
    };
    (p.x - cx).powi(2) + (p.y - cy).powi(2) > r * r
}

/// Does what the key under `p` does.
fn press(m: &mut dyn Machine, p: Point) -> Result<()> {
    let (Some(s), Some(f)) = (shown(), frame()) else {
        return Ok(());
    };
    // A tap between keys goes to the nearest one in its row, as on iOS.
    let keys = keys(s, f.width, f.y);
    let Some(&(_, action)) = keys
        .iter()
        .filter(|(r, _)| p.y >= r.y - 5.5 && p.y < r.y + r.height + 5.5)
        .min_by(|(a, _), (b, _)| {
            let d = |r: &Rect| (p.x - (r.x + r.width / 2.0)).abs() - r.width / 2.0;
            d(a).total_cmp(&d(b))
        })
    else {
        return Ok(());
    };
    match action {
        Action::Letter(c) => {
            let c = if s.shift { c.to_ascii_uppercase() } else { c };
            set_shown(Some(Shown { shift: false, ..s }));
            super::textinput::type_text(m, &c.to_string())
        }
        Action::Shift => {
            set_shown(Some(Shown {
                shift: !s.shift,
                ..s
            }));
            Ok(())
        }
        Action::Space => super::textinput::type_text(m, " "),
        Action::Stop => super::textinput::type_text(m, "."),
        Action::Return => super::textinput::type_text(m, "\n"),
        Action::Delete => super::textinput::delete_backward(m),
        Action::Numbers => Ok(()),
    }
}
