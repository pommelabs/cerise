//! The labels and image views UIKit's controls are built from.
//!
//! On iOS a control draws little itself: a tab bar's titles, a toolbar
//! item's title, a segmented control's segments and a navigation bar's
//! title are `UILabel`s, and their glyphs are `UIImageView`s, private
//! subviews the control keeps up to date. Cerise's controls do the same,
//! so text and images are laid out and drawn in one place (`UILabel` and
//! `UIImageView`) and a fix there reaches every control.
//!
//! A control keeps its parts in sync each frame, before it is drawn
//! ([`sync`]), from the same state it used to draw them from directly.
//! Parts are made on first use, stored on the control under a key, and
//! hidden rather than removed when not shown. Like UIKit's, they don't
//! take touches, so taps still reach the control.
//!
//! Sources: Apple's public UILabel, UIImageView and UIView documentation
//! (developer.apple.com/documentation/uikit), and the view hierarchies
//! iOS shows for these controls in Xcode's view debugger.

use cerise_abi::{Machine, Result};

use super::{style, view};
use crate::foundation::{self, props};
use crate::graphics::{Color, Rect};
use crate::objc::{self, Id};
use crate::text::{Face, Weight};

/// `NSTextAlignment` values.
pub(crate) const ALIGN_LEFT: i64 = 0;
pub(crate) const ALIGN_CENTER: i64 = 1;

/// Brings the parts of `obj` (one of the controls built from parts) up to
/// date with its state. Called on every visible view before a frame is
/// drawn.
pub(crate) fn sync(m: &mut dyn Machine, obj: Id) -> Result<()> {
    if objc::is_kind_of(obj, "_CeriseBarItemView") {
        super::toolbar::sync_parts(m, obj)?;
    } else if objc::is_kind_of(obj, "UITabBar") {
        super::tabbar::sync_parts(m, obj)?;
    } else if objc::is_kind_of(obj, "UISegmentedControl") {
        super::segmented::sync_parts(m, obj)?;
    } else if objc::is_kind_of(obj, "UINavigationBar") {
        super::navbar::sync_parts(m, obj)?;
    } else if objc::is_kind_of(obj, "_CeriseMenuView") {
        super::menu::sync_parts(m, obj)?;
    }
    Ok(())
}

/// Text as a control's label shows it.
pub(crate) struct Text<'a> {
    pub text: &'a str,
    pub face: Face,
    pub size: f64,
    pub color: Color,
    pub alignment: i64,
    /// Lines the label may wrap to: 1, or 0 for as many as it needs.
    pub lines: i64,
    /// Extra space between wrapped lines, as a paragraph style's
    /// `lineSpacing` gives it.
    pub line_spacing: f64,
    /// The label's frame in the control's bounds. A label centres its
    /// text vertically in it.
    pub frame: Rect,
}

/// A font that draws with `face` at `size`.
fn font_for(face: Face, size: f64) -> style::FontData {
    let weight = match face.weight {
        Weight::Regular => style::WEIGHT_REGULAR,
        Weight::Medium => 0.23,
        Weight::Semibold => 0.3,
        Weight::Bold => style::WEIGHT_BOLD,
    };
    style::FontData {
        size,
        weight,
        traits: if face.italic { style::TRAIT_ITALIC } else { 0 },
        design: if face.mono {
            style::Design::Monospaced
        } else {
            style::Design::Default
        },
    }
}

fn new_view(m: &mut dyn Machine, class: &str) -> Result<Id> {
    let cls = objc::class_named(class).unwrap_or(0);
    let v = objc::send(m, cls, "alloc", &[])?;
    objc::send_f(m, v, "initWithFrame:", &[], &[0.0; 4])
}

/// The part of `owner` stored under `key`, made (a `class` added on top
/// of its subviews) on first use.
fn part(m: &mut dyn Machine, owner: Id, key: &str, class: &str) -> Result<Id> {
    let v = props::get(owner, key);
    if v != 0 {
        return Ok(v);
    }
    let v = new_view(m, class)?;
    objc::send(m, owner, "addSubview:", &[v])?;
    objc::release(m, v)?;
    props::set_raw(owner, key, v);
    Ok(v)
}

fn set_frame(m: &mut dyn Machine, v: Id, frame: Rect) -> Result<()> {
    if view::view(v, |d| d.frame) != frame {
        view::set_frame(m, v, frame)?;
    }
    Ok(())
}

fn set_hidden(m: &mut dyn Machine, v: Id, hidden: bool) -> Result<()> {
    if view::view(v, |d| d.hidden) != hidden {
        objc::send(m, v, "setHidden:", &[hidden as u64])?;
    }
    Ok(())
}

/// A plain view of `owner` stored under `key`, at `frame`, that clips
/// the parts put in it to its bounds.
pub(crate) fn container(m: &mut dyn Machine, owner: Id, key: &str, frame: Rect) -> Result<Id> {
    let v = part(m, owner, key, "UIView")?;
    if !view::view(v, |d| d.clips) {
        objc::send(m, v, "setClipsToBounds:", &[1])?;
        props::set_raw(v, "isUserInteractionEnabled", 0);
    }
    set_frame(m, v, frame)?;
    set_hidden(m, v, false)?;
    Ok(v)
}

/// Hides the part of `owner` stored under `key`, if it has one.
pub(crate) fn hide(m: &mut dyn Machine, owner: Id, key: &str) -> Result<()> {
    let v = props::get(owner, key);
    if v != 0 {
        set_hidden(m, v, true)?;
    }
    Ok(())
}

/// Shows `t` in the label of `owner` stored under `key`.
pub(crate) fn label(m: &mut dyn Machine, owner: Id, key: &str, t: &Text) -> Result<Id> {
    let l = part(m, owner, key, "UILabel")?;
    let (text, attributed, font, color, alignment, lines) = view::view(l, |d| {
        let d = d.label.as_ref();
        (
            d.map_or(0, |d| d.text),
            d.map_or(0, |d| d.attributed),
            d.map_or(0, |d| d.font),
            d.map_or(0, |d| d.color),
            d.map_or(-1, |d| d.alignment),
            d.map_or(-1, |d| d.lines),
        )
    });
    if foundation::string_value(text).as_deref() != Some(t.text)
        || view::line_spacing(attributed) != t.line_spacing
    {
        let s = foundation::new_string(t.text);
        if t.line_spacing > 0.0 {
            let a = spaced(m, s, t.line_spacing)?;
            objc::send(m, l, "setAttributedText:", &[a])?;
            objc::release(m, a)?;
        } else {
            objc::send(m, l, "setText:", &[s])?;
        }
        objc::release(m, s)?;
    }
    if style::font_value(font) != Some((t.face, t.size)) {
        let f = style::new_font_with(font_for(t.face, t.size));
        objc::send(m, l, "setFont:", &[f])?;
        objc::release(m, f)?;
    }
    if style::color_value(color) != Some(t.color) {
        let c = style::new_color(t.color);
        objc::send(m, l, "setTextColor:", &[c])?;
        objc::release(m, c)?;
    }
    if alignment != t.alignment {
        objc::send(m, l, "setTextAlignment:", &[t.alignment as u64])?;
    }
    if lines != t.lines {
        objc::send(m, l, "setNumberOfLines:", &[t.lines as u64])?;
    }
    set_frame(m, l, t.frame)?;
    set_hidden(m, l, false)?;
    Ok(l)
}

/// `s` as an attributed string whose paragraph style puts `spacing`
/// between its lines.
fn spaced(m: &mut dyn Machine, s: Id, spacing: f64) -> Result<Id> {
    let cls = objc::class_named("NSMutableParagraphStyle").unwrap_or(0);
    let ps = objc::send(m, cls, "alloc", &[])?;
    let ps = objc::send(m, ps, "init", &[])?;
    objc::send_f(m, ps, "setLineSpacing:", &[], &[spacing])?;
    let key = foundation::static_string("NSParagraphStyle");
    let cls = objc::class_named("NSDictionary").unwrap_or(0);
    let attrs = objc::send(m, cls, "dictionaryWithObject:forKey:", &[ps, key])?;
    objc::release(m, ps)?;
    let cls = objc::class_named("NSAttributedString").unwrap_or(0);
    let a = objc::send(m, cls, "alloc", &[])?;
    objc::send(m, a, "initWithString:attributes:", &[s, attrs])
}

/// Shows `image` at its own size in `frame` (in `owner`'s bounds) in the
/// image view of `owner` stored under `key`. Unless the image is
/// always-original or has a tint of its own, it is drawn as a template in
/// `color`, as controls draw their glyphs; `alpha` is the image view's.
pub(crate) fn image(
    m: &mut dyn Machine,
    owner: Id,
    key: &str,
    image: Id,
    color: Color,
    alpha: f64,
    frame: Rect,
) -> Result<Id> {
    let v = part(m, owner, key, "UIImageView")?;
    if props::get(v, "_templateImages") == 0 {
        // Automatic images draw as templates, in the colour the control
        // chose rather than one inherited from its superviews.
        props::set_raw(v, "_templateImages", 1);
        props::set_raw(v, "_configurationTint", 1);
    }
    if view::view(v, |d| d.image) != Some(image) {
        objc::send(m, v, "setImage:", &[image])?;
    }
    if style::color_value(props::get(v, "_tintColor")) != Some(color) {
        let c = style::new_color(color);
        objc::send(m, v, "setTintColor:", &[c])?;
        objc::release(m, c)?;
    }
    if view::view(v, |d| d.alpha) != alpha {
        objc::send_f(m, v, "setAlpha:", &[], &[alpha])?;
    }
    set_frame(m, v, frame)?;
    set_hidden(m, v, false)?;
    Ok(v)
}
