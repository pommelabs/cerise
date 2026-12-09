//! UIKit: application and scene life cycle, windows, views, view
//! controllers, labels, images, colours, fonts and the screen.
//!
//! Behaviour follows Apple's public UIKit documentation and what apps can
//! observe from the outside. Drawing goes through [`crate::graphics`].

use cerise_abi::{Machine, Result};

use crate::graphics::{Point, Rect, Size};
use crate::objc::{self, Id};

pub mod accessibility;
pub mod app;
pub(crate) mod autolayout;
pub mod bars;
mod button;
mod cellconfig;
pub(crate) mod collection;
mod collection_compositional;
pub mod containers;
pub mod controls;
pub(crate) mod corners;
pub mod device;
pub mod drawing;
mod effects;
pub mod gestures;
pub mod image;
mod interactions;
pub(crate) mod keyboard;
pub mod layout;
mod listcontent;
mod menu;
mod navbar;
pub mod nib;
pub mod paragraph;
mod parts;
pub(crate) mod pasteboard;
pub mod presentation;
mod sceneaccessory;
pub mod scroll;
mod searchbar;
mod segmented;
mod slider;
mod stack;
mod statusbar;
pub mod style;
pub mod symbols;
mod tabbar;
mod table;
pub mod textinput;
pub mod textkit;
mod toolbar;
pub mod touch;
pub mod traits;
pub mod view;

pub(crate) fn ret(m: &mut dyn Machine, v: u64) -> Result<()> {
    m.set_x(0, v);
    Ok(())
}

pub(crate) fn ret_bool(m: &mut dyn Machine, v: bool) -> Result<()> {
    ret(m, v as u64)
}

pub(crate) fn ret_f(m: &mut dyn Machine, v: f64) -> Result<()> {
    m.set_d(0, v);
    Ok(())
}

/// `BOOL` arguments are the low byte of their register.
pub(crate) fn bool_arg(m: &dyn Machine, i: usize) -> bool {
    m.x(i) & 0xff != 0
}

/// A `CGRect` argument: a homogeneous aggregate passed in four `d` registers.
pub(crate) fn rect_arg(m: &dyn Machine, first: usize) -> Rect {
    Rect::new(m.d(first), m.d(first + 1), m.d(first + 2), m.d(first + 3))
}

pub(crate) fn ret_rect(m: &mut dyn Machine, r: Rect) -> Result<()> {
    for (i, v) in [r.x, r.y, r.width, r.height].into_iter().enumerate() {
        m.set_d(i, v);
    }
    Ok(())
}

pub(crate) fn point_arg(m: &dyn Machine, first: usize) -> Point {
    Point {
        x: m.d(first),
        y: m.d(first + 1),
    }
}

pub(crate) fn ret_point(m: &mut dyn Machine, p: Point) -> Result<()> {
    m.set_d(0, p.x);
    m.set_d(1, p.y);
    Ok(())
}

pub(crate) fn size_arg(m: &dyn Machine, first: usize) -> Size {
    Size {
        width: m.d(first),
        height: m.d(first + 1),
    }
}

pub(crate) fn ret_size(m: &mut dyn Machine, s: Size) -> Result<()> {
    m.set_d(0, s.width);
    m.set_d(1, s.height);
    Ok(())
}

/// Stores `new` in a strong slot: retains it and returns the old value,
/// which the caller releases once it no longer borrows the payload.
pub(crate) fn store_strong(slot: &mut Id, new: Id) -> Id {
    std::mem::replace(slot, objc::retain(new))
}

pub(crate) fn setup() {
    style::setup();
    view::setup();
    view::setup_extras();
    bars::setup();
    bars::setup_items();
    bars::setup_navigation_bar();
    bars::setup_toolbar();
    layout::setup();
    containers::setup();
    tabbar::setup();
    menu::setup();
    containers::setup_animations();
    containers::setup_page_view_controller();
    containers::setup_arrangement_view_controller();
    presentation::setup();
    effects::setup();
    corners::setup();
    accessibility::setup();
    accessibility::setup_custom_action();
    controls::setup();
    segmented::setup();
    slider::setup();
    toolbar::setup();
    navbar::setup();
    searchbar::setup_controller();
    button::setup();
    stack::setup();
    interactions::setup();
    pasteboard::setup();
    gestures::setup();
    scroll::setup();
    layout::setup_scroll_guides();
    collection::setup();
    table::setup();
    cellconfig::setup();
    listcontent::setup();
    scroll::setup_edge_effects();
    image::setup();
    drawing::setup();
    app::setup();
    sceneaccessory::setup();
    device::setup();
    traits::setup();
    paragraph::setup();
    textkit::setup();
    textinput::setup();
    searchbar::setup();
    traits::setup_text_adjusting();
    nib::setup();
    touch::setup();
}
