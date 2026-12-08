//! Showing a `UIMenu`: what a bar button item with a menu (and no action),
//! or a button that shows its menu as its primary action, opens when
//! tapped. The menu floats over the window on a glass panel the width of
//! iOS 26's menus, from the edge of the control it opened from: its rows
//! are the menu's actions, with inline submenus as sections (a separator,
//! then the submenu's title as a header) and deferred elements filled in
//! by their providers. Tapping an action runs its handler and closes the
//! menu; tapping outside closes it.
//!
//! Sources: Apple's public UIMenu, UIAction, UIDeferredMenuElement and
//! UIContextMenuInteraction documentation for the behaviour; sizes and
//! colours are measured from the iOS 27.2 Simulator showing VLC for iOS's
//! display options, … and app menus.

use std::collections::HashMap;
use std::sync::Mutex;

use cerise_abi::{Machine, Result};

use super::{parts, view};
use crate::foundation::{self, collections, props};
use crate::graphics::{rounded_rect, Color, DrawOp, PathEl, Point, Rect, Stroke};
use crate::objc::{self, Id};
use crate::text::{self, Face, Weight};

/// The panel is 250pt wide, with 10pt above its first row and below its
/// last.
const WIDTH: f64 = 250.0;
const PAD: f64 = 10.0;
/// A row of one line is 42pt tall; a section header 28pt; the gap that
/// separates sections (with its hairline in the middle) 20pt.
const ROW: f64 = 42.0;
const HEADER: f64 = 28.0;
const GAP: f64 = 20.0;
const TITLE_SIZE: f64 = 17.0;
const SMALL_SIZE: f64 = 13.0;
/// Where a row's content starts from the panel's leading edge: with a
/// checkmark column, the checkmark's centre, the image's centre and the
/// title (with and without an image); without one, the image's centre and
/// the title.
const CHECK_X: f64 = 27.0;
const CHECKED_IMAGE_X: f64 = 55.0;
const CHECKED_TEXT_X: f64 = 79.0;
const CHECKED_PLAIN_TEXT_X: f64 = 43.0;
const IMAGE_X: f64 = 40.0;
const TEXT_X: f64 = 64.0;
const PLAIN_TEXT_X: f64 = 20.0;
const RIGHT_PAD: f64 = 20.0;
/// The panel ends at least this far from the bottom of the screen; longer
/// menus are cut off (iOS scrolls them).
const BOTTOM_LIMIT: f64 = 302.0;
/// UIMenuOptionsDisplayInline, UIMenuElementAttributesDisabled and
/// UIMenuElementAttributesDestructive, UIMenuElementStateOn.
const DISPLAY_INLINE: u64 = 1;
const DISABLED: u64 = 1;
const DESTRUCTIVE: u64 = 2;
const STATE_ON: u64 = 1;

#[derive(Clone)]
enum Row {
    Header(String),
    Separator,
    Action {
        element: Id,
        title: String,
        subtitle: Option<String>,
        image: Id,
        checked: bool,
        disabled: bool,
        destructive: bool,
        /// A submenu that opens in place.
        submenu: bool,
    },
}

struct Shown {
    rows: Vec<Row>,
    /// The panel, in the overlay's coordinates.
    panel: Rect,
    /// Whether any row has a checkmark, which shifts every row's content.
    checks: bool,
    /// What opened the menu, the sender actions see.
    sender: Id,
}

crate::process_local! {
    static SHOWN: Mutex<HashMap<Id, Shown>> = Mutex::new(HashMap::new());
}

fn title_face() -> Face {
    Face::system(Weight::Regular, TITLE_SIZE)
}

fn small_face() -> Face {
    Face::system(Weight::Regular, SMALL_SIZE)
}

/// The elements a deferred element's provider gives, by calling it with a
/// completion block that keeps them.
fn deferred_elements(m: &mut dyn Machine, element: Id) -> Result<Vec<Id>> {
    let provider = props::get(element, "_provider");
    if provider == 0 {
        return Ok(Vec::new());
    }
    crate::process_local! {
        static INVOKE: crate::process::Cell<u64> = const { crate::process::Cell::new(0) };
    }
    let mut f = INVOKE.with(|i| i.get());
    if f == 0 {
        f = cerise_abi::register("UIDeferredMenuElement completion", |m| {
            let (block, elements) = (m.x(0), m.x(1));
            let slot = crate::blocks::captured(block, 0);
            let copy = if elements == 0 {
                0
            } else {
                objc::send(m, elements, "copy", &[])?
            };
            // SAFETY: the slot the menu allocated for the result.
            unsafe { crate::mem::write(slot, copy) };
            Ok(())
        });
        INVOKE.with(|i| i.set(f));
    }
    let slot = crate::mem::alloc(8);
    // SAFETY: a fresh 8-byte slot.
    unsafe { crate::mem::write(slot, 0u64) };
    let completion = crate::blocks::host_block(f, &[slot]);
    crate::blocks::invoke(m, provider, &[completion])?;
    // SAFETY: as above.
    let result = unsafe { crate::mem::read::<u64>(slot) };
    crate::mem::free(slot);
    let items = collections::items(result);
    if result != 0 {
        objc::release(m, result)?;
    }
    Ok(items)
}

fn string(obj: Id, key: &str) -> Option<String> {
    foundation::string_value(props::get(obj, key)).filter(|s| !s.is_empty())
}

/// The rows for `elements`, with inline submenus as sections.
fn rows_for(m: &mut dyn Machine, elements: &[Id], rows: &mut Vec<Row>) -> Result<()> {
    for &e in elements {
        if objc::is_kind_of(e, "UIDeferredMenuElement") {
            let more = deferred_elements(m, e)?;
            rows_for(m, &more, rows)?;
        } else if objc::is_kind_of(e, "UIMenu") {
            let children = collections::items(props::get(e, "children"));
            if props::get(e, "options") & DISPLAY_INLINE != 0 {
                if !rows.is_empty() && !matches!(rows.last(), Some(Row::Separator)) {
                    rows.push(Row::Separator);
                }
                if let Some(t) = string(e, "title") {
                    rows.push(Row::Header(t));
                }
                rows_for(m, &children, rows)?;
                rows.push(Row::Separator);
            } else {
                rows.push(Row::Action {
                    element: e,
                    title: string(e, "title").unwrap_or_default(),
                    subtitle: string(e, "subtitle"),
                    image: props::get(e, "image"),
                    checked: false,
                    disabled: false,
                    destructive: false,
                    submenu: true,
                });
            }
        } else {
            let attributes = props::get(e, "attributes");
            rows.push(Row::Action {
                element: e,
                title: string(e, "title").unwrap_or_default(),
                subtitle: string(e, "subtitle"),
                image: props::get(e, "image"),
                checked: props::get(e, "state") == STATE_ON,
                disabled: attributes & DISABLED != 0,
                destructive: attributes & DESTRUCTIVE != 0,
                submenu: false,
            });
        }
    }
    Ok(())
}

/// Trims separators from the ends and doubled ones.
fn tidy(rows: Vec<Row>) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for r in rows {
        if matches!(r, Row::Separator)
            && (out.is_empty() || matches!(out.last(), Some(Row::Separator)))
        {
            continue;
        }
        out.push(r);
    }
    while matches!(out.last(), Some(Row::Separator)) {
        out.pop();
    }
    out
}

fn text_x(row_image: bool, checks: bool) -> f64 {
    match (checks, row_image) {
        (true, true) => CHECKED_TEXT_X,
        (true, false) => CHECKED_PLAIN_TEXT_X,
        (false, true) => TEXT_X,
        (false, false) => PLAIN_TEXT_X,
    }
}

/// A row's height: one line of title, plus its subtitle's lines.
fn row_height(row: &Row, checks: bool) -> f64 {
    match row {
        Row::Header(_) => HEADER,
        Row::Separator => GAP,
        Row::Action {
            subtitle, image, ..
        } => match subtitle {
            None => ROW,
            Some(s) => {
                let width = WIDTH - text_x(*image != 0, checks) - RIGHT_PAD;
                let n = text::wrap(small_face(), SMALL_SIZE, s, width, 0)
                    .len()
                    .max(1);
                ROW + n as f64 * 18.0
            }
        },
    }
}

/// Opens `menu` (a UIMenu) or `elements` from `source`, a view on screen.
pub(crate) fn show(m: &mut dyn Machine, source: Id, elements: &[Id], sender: Id) -> Result<()> {
    let window = view::window_of(source);
    if window == 0 {
        return Ok(());
    }
    // The menu a control carries is the panel itself: its children are
    // the rows, under its title if it has one.
    let mut rows = Vec::new();
    for &e in elements {
        if objc::is_kind_of(e, "UIMenu") {
            if let Some(t) = string(e, "title") {
                rows.push(Row::Header(t));
            }
            let children = collections::items(props::get(e, "children"));
            rows_for(m, &children, &mut rows)?;
        } else {
            rows_for(m, &[e], &mut rows)?;
        }
    }
    let rows = tidy(rows);
    if rows.is_empty() {
        return Ok(());
    }
    let checks = rows
        .iter()
        .any(|r| matches!(r, Row::Action { checked: true, .. }));
    let screen = super::style::screen_bounds();
    let height = 2.0 * PAD + rows.iter().map(|r| row_height(r, checks)).sum::<f64>();
    let height = height.min(screen.height - BOTTOM_LIMIT - 62.0).max(ROW);
    // From the control's edge nearer the screen's: its top, and its
    // leading edge when it is in the leading half, else its trailing one.
    // A grouped bar item opens the menu from its group's capsule.
    let group = props::get(source, "_groupView");
    let r = view::frame_on_screen(if group != 0 { group } else { source });
    let x = if r.x + r.width / 2.0 < screen.width / 2.0 {
        r.x
    } else {
        r.x + r.width - WIDTH
    };
    let panel = Rect::new(
        x.clamp(16.0, screen.width - 16.0 - WIDTH),
        r.y,
        WIDTH,
        height,
    );
    let cls = objc::class_named("_CeriseMenuView").unwrap_or_else(view::view_class);
    let overlay = objc::send(m, cls, "alloc", &[])?;
    let overlay = objc::send_f(
        m,
        overlay,
        "initWithFrame:",
        &[],
        &[0.0, 0.0, screen.width, screen.height],
    )?;
    SHOWN.with(|s| {
        s.lock().unwrap().insert(
            overlay,
            Shown {
                rows,
                panel,
                checks,
                sender,
            },
        )
    });
    view::add_subview(m, window, overlay)?;
    objc::release(m, overlay)
}

fn close(m: &mut dyn Machine, overlay: Id) -> Result<()> {
    SHOWN.with(|s| s.lock().unwrap().remove(&overlay));
    view::remove_from_superview(m, overlay)
}

/// A tap on the overlay: on an action, runs it; anywhere, closes the menu
/// (a submenu replaces the menu's rows instead).
pub(crate) fn tapped(m: &mut dyn Machine, overlay: Id, p: Point) -> Result<()> {
    let hit = SHOWN.with(|s| {
        let s = s.lock().unwrap();
        let shown = s.get(&overlay)?;
        let panel = shown.panel;
        if p.x < panel.x
            || p.x > panel.x + panel.width
            || p.y < panel.y
            || p.y > panel.y + panel.height
        {
            return Some(None);
        }
        let mut y = panel.y + PAD;
        for row in &shown.rows {
            let h = row_height(row, shown.checks);
            if p.y >= y && p.y < y + h {
                return Some(Some((row.clone(), shown.sender)));
            }
            y += h;
        }
        Some(Some((Row::Separator, shown.sender)))
    });
    match hit {
        None => Ok(()),
        Some(None) => close(m, overlay),
        Some(Some((
            Row::Action {
                element,
                disabled: false,
                submenu,
                ..
            },
            sender,
        ))) => {
            if submenu {
                let children = collections::items(props::get(element, "children"));
                let mut rows = Vec::new();
                rows_for(m, &children, &mut rows)?;
                let rows = tidy(rows);
                SHOWN.with(|s| {
                    if let Some(shown) = s.lock().unwrap().get_mut(&overlay) {
                        shown.checks = rows
                            .iter()
                            .any(|r| matches!(r, Row::Action { checked: true, .. }));
                        let height = 2.0 * PAD
                            + rows
                                .iter()
                                .map(|r| row_height(r, shown.checks))
                                .sum::<f64>();
                        shown.panel.height = height;
                        shown.rows = rows;
                    }
                });
                view::view(overlay, |v| v.needs_display = true);
                return Ok(());
            }
            close(m, overlay)?;
            if objc::is_kind_of(element, "UIAction") {
                super::button::perform(m, element, sender)?;
            } else if objc::is_kind_of(element, "UICommand") {
                let action = props::get(element, "action");
                if action != 0 {
                    let app = objc::class_named("UIApplication").unwrap_or(0);
                    let app = objc::send(m, app, "sharedApplication", &[])?;
                    objc::send(
                        m,
                        app,
                        "sendAction:to:from:forEvent:",
                        &[action, 0, element, 0],
                    )?;
                }
            }
            Ok(())
        }
        Some(Some(_)) => Ok(()),
    }
}

/// Draws an open menu: the glass panel, its separators and checkmarks.
/// Its rows' titles, subtitles and images are labels and image views in a
/// content view over the panel (see [`sync_parts`]).
pub(crate) fn ops(obj: Id, rect: Rect, alpha: f64, clip: Option<Rect>, ops: &mut Vec<DrawOp>) {
    let Some((rows, panel, checks)) = SHOWN.with(|s| {
        s.lock()
            .unwrap()
            .get(&obj)
            .map(|v| (v.rows.clone(), v.panel, v.checks))
    }) else {
        return;
    };
    let panel = Rect::new(
        rect.x + panel.x,
        rect.y + panel.y,
        panel.width,
        panel.height,
    );
    let radius = 26.0;
    let shape = rounded_rect(panel, [radius; 4]);
    ops.push(DrawOp::Shadow {
        path: shape.clone(),
        color: Color::rgba(0.0, 0.0, 0.0, 0.12 * alpha),
        blur: 30.0,
        clip,
    });
    ops.push(DrawOp::Path {
        path: shape,
        color: Color::rgba(1.0, 1.0, 1.0, 0.92 * alpha),
        stroke: None,
        clip,
    });
    let inner = Some(
        clip.map_or(Some(panel), |c| c.intersection(&panel))
            .unwrap_or(panel),
    );
    let mut y = panel.y + PAD;
    for row in &rows {
        let h = row_height(row, checks);
        match row {
            Row::Separator => {
                let ly = (y + h / 2.0).round();
                ops.push(DrawOp::Path {
                    path: vec![
                        PathEl::MoveTo(Point { x: panel.x, y: ly }),
                        PathEl::LineTo(Point {
                            x: panel.x + panel.width,
                            y: ly,
                        }),
                    ],
                    color: Color::rgba(0.0, 0.0, 0.0, 0.1 * alpha),
                    stroke: Some(Stroke::solid(1.0)),
                    clip: inner,
                });
            }
            Row::Action {
                checked: true,
                disabled,
                destructive,
                ..
            } => {
                let color = row_color(*disabled, *destructive).with_alpha_scaled(alpha);
                let mid = y + ROW / 2.0;
                let cx = panel.x + CHECK_X;
                ops.push(DrawOp::Path {
                    path: vec![
                        PathEl::MoveTo(Point {
                            x: cx - 5.5,
                            y: mid + 0.5,
                        }),
                        PathEl::LineTo(Point {
                            x: cx - 1.5,
                            y: mid + 4.5,
                        }),
                        PathEl::LineTo(Point {
                            x: cx + 5.5,
                            y: mid - 5.0,
                        }),
                    ],
                    color,
                    stroke: Some(Stroke {
                        width: 2.0,
                        dash: None,
                        round_cap: true,
                    }),
                    clip: inner,
                });
            }
            _ => {}
        }
        y += h;
        if y > panel.y + panel.height {
            break;
        }
    }
}

/// The colour of an action's title and image.
fn row_color(disabled: bool, destructive: bool) -> Color {
    if disabled {
        Color::rgba(0.0, 0.0, 0.0, 0.3)
    } else if destructive {
        Color::rgba(1.0, 0.22, 0.24, 1.0)
    } else {
        Color::rgba(0.0, 0.0, 0.0, 1.0)
    }
}

/// Shows the open menu's rows in a content view over its panel, which
/// cuts off rows that don't fit: each header and title in a label, each
/// subtitle in a label that wraps, and each image in an image view.
pub(crate) fn sync_parts(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let Some((rows, panel, checks)) = SHOWN.with(|s| {
        s.lock()
            .unwrap()
            .get(&obj)
            .map(|v| (v.rows.clone(), v.panel, v.checks))
    }) else {
        return parts::hide(m, obj, "_menuContent");
    };
    let content = parts::container(m, obj, "_menuContent", panel)?;
    let secondary = Color::rgba(0.235, 0.235, 0.263, 0.6);
    let metrics = text::line_metrics(title_face(), TITLE_SIZE);
    let small = text::line_metrics(small_face(), SMALL_SIZE);
    // Subtitle lines are 18pt apart.
    let spacing = 18.0 - small.line_height;
    let label = |m: &mut dyn Machine, key: String, t: &str, face, size, color, frame, lines| {
        parts::label(
            m,
            content,
            &key,
            &parts::Text {
                text: t,
                face,
                size,
                color,
                alignment: parts::ALIGN_LEFT,
                lines,
                line_spacing: if lines == 1 { 0.0 } else { spacing },
                frame,
            },
        )
        .map(|_| ())
    };
    let mut y = PAD;
    let mut shown = 0;
    for (k, row) in rows.iter().enumerate() {
        let h = row_height(row, checks);
        let (text_key, sub_key, image_key) = (
            format!("_menuText{k}"),
            format!("_menuSubtitle{k}"),
            format!("_menuImage{k}"),
        );
        match row {
            Row::Separator => {
                parts::hide(m, content, &text_key)?;
                parts::hide(m, content, &sub_key)?;
                parts::hide(m, content, &image_key)?;
            }
            Row::Header(t) => {
                let x = text_x(false, checks);
                let frame = Rect::new(x, y, panel.width - x, h);
                label(
                    m,
                    text_key,
                    t,
                    small_face(),
                    SMALL_SIZE,
                    secondary,
                    frame,
                    1,
                )?;
                parts::hide(m, content, &sub_key)?;
                parts::hide(m, content, &image_key)?;
            }
            Row::Action {
                title,
                subtitle,
                image,
                disabled,
                destructive,
                ..
            } => {
                let color = row_color(*disabled, *destructive);
                let mid = y + ROW / 2.0;
                if *image != 0 {
                    let s = super::image::image_size(*image);
                    let cx = if checks { CHECKED_IMAGE_X } else { IMAGE_X };
                    let at = Rect::new(cx - s.width / 2.0, mid - s.height / 2.0, s.width, s.height);
                    parts::image(m, content, &image_key, *image, color, 1.0, at)?;
                } else {
                    parts::hide(m, content, &image_key)?;
                }
                let x = text_x(*image != 0, checks);
                let frame = Rect::new(x, y, panel.width - x, ROW);
                label(
                    m,
                    text_key,
                    title,
                    title_face(),
                    TITLE_SIZE,
                    color,
                    frame,
                    1,
                )?;
                match subtitle {
                    Some(s) => {
                        let width = panel.width - RIGHT_PAD - x;
                        let n = text::wrap(small_face(), SMALL_SIZE, s, width, 0)
                            .len()
                            .max(1);
                        let baseline = y + (ROW - metrics.line_height) / 2.0 + metrics.ascent;
                        let frame = Rect::new(
                            x,
                            baseline + 20.0 - small.ascent,
                            width,
                            18.0 * n as f64 - spacing,
                        );
                        label(m, sub_key, s, small_face(), SMALL_SIZE, secondary, frame, 0)?;
                    }
                    None => parts::hide(m, content, &sub_key)?,
                }
            }
        }
        shown = k + 1;
        y += h;
        if y > panel.height {
            break;
        }
    }
    // Rows cut off, or gone since the menu last showed, hide their parts.
    for k in shown.. {
        let keys = [
            format!("_menuText{k}"),
            format!("_menuSubtitle{k}"),
            format!("_menuImage{k}"),
        ];
        if keys.iter().all(|key| props::get(content, key) == 0) {
            break;
        }
        for key in &keys {
            parts::hide(m, content, key)?;
        }
    }
    Ok(())
}

pub(crate) fn setup() {
    let cls = objc::define_class("_CeriseMenuView", Some(view::view_class()), false);
    objc::add_method(cls, "touchesEnded:withEvent:", |m| {
        let (obj, touches) = (m.x(0), m.x(2));
        let Some(t) = collections::items(touches).into_iter().next() else {
            return Ok(());
        };
        let p = super::touch::location_in(t, obj);
        tapped(m, obj, p)
    });
    for sel in [
        "touchesBegan:withEvent:",
        "touchesMoved:withEvent:",
        "touchesCancelled:withEvent:",
    ] {
        objc::add_method(cls, sel, |_| Ok(()));
    }
}
