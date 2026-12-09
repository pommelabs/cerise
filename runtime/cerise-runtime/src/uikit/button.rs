//! `UIButton`, with its per-state titles, colours and images and with
//! `UIButtonConfiguration`; `UIBackgroundConfiguration`; and `UIAction`.
//!
//! A button lays out an image view and a title label (and a subtitle label
//! for configurations that have one) inside its content insets. Without a
//! configuration it shows the title, title colour and image set for its
//! current state, falling back to the normal state's. With one, the
//! configuration's style decides the colours, background and insets.
//!
//! Written from Apple's UIKit documentation. Sizes and colours UIKit leaves
//! undocumented (a configuration's default insets and fonts, the tinted and
//! glass backgrounds) are close to what the Simulator shows.

use cerise_abi::{HostFn, Machine, Result};

use super::style::{color_value, new_color, new_font};
use super::{bool_arg, ret, ret_bool, ret_size, view};
use crate::foundation::{self, props};
use crate::graphics::{Color, Rect, Size};
use crate::objc::{self, Class, Id};

// UIControlState bits.
const HIGHLIGHTED: u64 = 1;
const DISABLED: u64 = 2;
const SELECTED: u64 = 4;

/// The states a button keeps values for: normal, highlighted, disabled and
/// selected.
const STATES: [u64; 4] = [0, HIGHLIGHTED, DISABLED, SELECTED];

/// What a button keeps per state, and whether the property copies.
const PER_STATE: &[(&str, bool)] = &[
    ("title", true),
    ("attributedTitle", true),
    ("titleColor", false),
    ("titleShadowColor", false),
    ("image", false),
    ("backgroundImage", false),
    ("symbolConfiguration", false),
];

// UIButtonType.
const TYPE_CUSTOM: u64 = 0;
const TYPE_SYSTEM: u64 = 1;

/// The configuration styles, in the order of their class constructors.
const STYLES: &[&str] = &[
    "plainButtonConfiguration",
    "tintedButtonConfiguration",
    "grayButtonConfiguration",
    "filledButtonConfiguration",
    "borderlessButtonConfiguration",
    "borderedButtonConfiguration",
    "borderedTintedButtonConfiguration",
    "borderedProminentButtonConfiguration",
    "glassButtonConfiguration",
    "clearGlassButtonConfiguration",
    "prominentGlassButtonConfiguration",
    "prominentClearGlassButtonConfiguration",
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Style {
    Plain,
    Tinted,
    Gray,
    Filled,
    Glass,
    ClearGlass,
    ProminentGlass,
    ProminentClearGlass,
}

fn style_of(index: u64) -> Style {
    match index {
        1 | 6 => Style::Tinted,
        2 | 5 => Style::Gray,
        3 | 7 => Style::Filled,
        8 => Style::Glass,
        9 => Style::ClearGlass,
        10 => Style::ProminentGlass,
        11 => Style::ProminentClearGlass,
        _ => Style::Plain,
    }
}

// UIButtonConfigurationSize.
const SIZE_SMALL: u64 = 1;
const SIZE_MINI: u64 = 2;
const SIZE_LARGE: u64 = 3;

/// A configuration's default content insets (top, leading, bottom,
/// trailing) and title point size, by button size.
fn size_metrics(size: u64) -> ([f64; 4], f64) {
    match size {
        SIZE_SMALL => ([5.0, 10.0, 5.0, 10.0], 15.0),
        SIZE_MINI => ([3.0, 8.0, 3.0, 8.0], 12.0),
        SIZE_LARGE => ([14.0, 20.0, 14.0, 20.0], 17.0),
        _ => ([7.0, 12.0, 7.0, 12.0], 17.0),
    }
}

/// The foreground and background colours of a configuration style, given
/// its base colours (if set) and the button's tint.
fn style_colors(
    style: Style,
    base_fg: Option<Color>,
    base_bg: Option<Color>,
    tint: Color,
) -> (Color, Option<Color>) {
    const WHITE: Color = Color::rgba(1.0, 1.0, 1.0, 1.0);
    const LABEL: Color = Color::rgba(0.0, 0.0, 0.0, 1.0);
    let accent = base_bg.unwrap_or(tint);
    match style {
        Style::Plain => (base_fg.unwrap_or(tint), base_bg),
        Style::Tinted => (
            base_fg.unwrap_or(tint),
            Some(base_bg.unwrap_or(Color { a: 0.15, ..tint })),
        ),
        Style::Gray => (
            base_fg.unwrap_or(tint),
            Some(base_bg.unwrap_or(Color::rgba(0.463, 0.463, 0.502, 0.12))),
        ),
        Style::Filled | Style::ProminentGlass => (base_fg.unwrap_or(WHITE), Some(accent)),
        Style::ProminentClearGlass => (
            base_fg.unwrap_or(WHITE),
            Some(Color {
                a: accent.a * 0.8,
                ..accent
            }),
        ),
        Style::Glass => (
            base_fg.unwrap_or(LABEL),
            Some(base_bg.unwrap_or(Color::rgba(1.0, 1.0, 1.0, 0.7))),
        ),
        Style::ClearGlass => (
            base_fg.unwrap_or(LABEL),
            Some(base_bg.unwrap_or(Color::rgba(1.0, 1.0, 1.0, 0.2))),
        ),
    }
}

// UIButtonConfigurationCornerStyle.
const CORNER_FIXED: i64 = -1;
const CORNER_SMALL: i64 = 1;
const CORNER_MEDIUM: i64 = 2;
const CORNER_LARGE: i64 = 3;
const CORNER_CAPSULE: i64 = 4;

/// The corner radius of a configured button's background.
fn corner_radius(style: Style, corner: i64, fixed: f64, height: f64) -> f64 {
    let glass = matches!(
        style,
        Style::Glass | Style::ClearGlass | Style::ProminentGlass | Style::ProminentClearGlass
    );
    match corner {
        CORNER_FIXED => fixed,
        CORNER_SMALL => 4.0,
        CORNER_MEDIUM => 8.0,
        CORNER_LARGE => 12.0,
        CORNER_CAPSULE => height / 2.0,
        _ if glass => height / 2.0,
        _ => 8.0,
    }
}

/// Where content sits along one axis: UIControlContentHorizontalAlignment
/// (center, left, right, fill, leading, trailing) or the vertical one
/// (center, top, bottom, fill).
fn align(start: f64, avail: f64, len: f64, alignment: u64) -> (f64, f64) {
    match alignment {
        1 | 4 => (start, len),
        2 | 5 => (start + avail - len, len),
        3 => (start, avail),
        _ => (start + (avail - len) / 2.0, len),
    }
}

// NSDirectionalRectEdge.
const EDGE_TOP: u64 = 1;
const EDGE_BOTTOM: u64 = 4;
const EDGE_TRAILING: u64 = 8;

/// The frames of the image and of the title block inside `content`, with
/// the image on `placement`'s side of the title and `padding` between
/// them.
fn arrange(
    content: Rect,
    image: Size,
    title: Size,
    padding: f64,
    placement: u64,
    h_align: u64,
    v_align: u64,
) -> (Rect, Rect) {
    let has_image = image.width > 0.0 && image.height > 0.0;
    let has_title = title.width > 0.0 && title.height > 0.0;
    let gap = if has_image && has_title { padding } else { 0.0 };
    let vertical = placement == EDGE_TOP || placement == EDGE_BOTTOM;
    let (w, h) = if vertical {
        (
            image.width.max(title.width),
            image.height + gap + title.height,
        )
    } else {
        (
            image.width + gap + title.width,
            image.height.max(title.height),
        )
    };
    let (x, w) = align(content.x, content.width, w.min(content.width), h_align);
    let (y, h) = align(content.y, content.height, h.min(content.height), v_align);
    if vertical {
        let center = |s: Size, top: f64| Rect::new(x + (w - s.width) / 2.0, top, s.width, s.height);
        if placement == EDGE_TOP {
            (center(image, y), center(title, y + image.height + gap))
        } else {
            (center(image, y + title.height + gap), center(title, y))
        }
    } else {
        let tw = (w - image.width - gap).max(0.0);
        let mid = |s_h: f64| y + (h - s_h) / 2.0;
        if placement == EDGE_TRAILING {
            (
                Rect::new(x + tw + gap, mid(image.height), image.width, image.height),
                Rect::new(x, mid(title.height), tw, title.height),
            )
        } else {
            (
                Rect::new(x, mid(image.height), image.width, image.height),
                Rect::new(x + image.width + gap, mid(title.height), tw, title.height),
            )
        }
    }
}

fn key(kind: &str, state: u64) -> String {
    format!("_{kind}{state}")
}

/// The control state of `obj`.
fn state(obj: Id) -> u64 {
    let mut s = 0;
    if props::get(obj, "isHighlighted") & 0xff != 0 {
        s |= HIGHLIGHTED;
    }
    if props::get(obj, "isEnabled") & 0xff == 0 {
        s |= DISABLED;
    }
    if props::get(obj, "isSelected") & 0xff != 0 {
        s |= SELECTED;
    }
    s
}

/// The value of `kind` for the button's current state: the one set for
/// that state, or else the normal state's.
fn for_state(obj: Id, kind: &str) -> Id {
    let s = state(obj);
    let exact = if STATES.contains(&s) {
        props::get(obj, &key(kind, s))
    } else {
        0
    };
    if exact != 0 {
        exact
    } else {
        props::get(obj, &key(kind, 0))
    }
}

fn new_view(m: &mut dyn Machine, class: &str) -> Result<Id> {
    let cls = objc::class_named(class).unwrap_or(0);
    let v = objc::send(m, cls, "alloc", &[])?;
    objc::send_f(m, v, "initWithFrame:", &[], &[0.0; 4])
}

/// The button's image view and title label, made on first use.
fn parts(m: &mut dyn Machine, obj: Id) -> Result<(Id, Id)> {
    let (mut image, mut label) = (
        props::get(obj, "_imageView"),
        props::get(obj, "_titleLabel"),
    );
    if image == 0 {
        image = new_view(m, "UIImageView")?;
        objc::send(m, image, "setHidden:", &[1])?;
        objc::send(m, obj, "addSubview:", &[image])?;
        props::set_raw(obj, "_imageView", image);
    }
    if label == 0 {
        label = new_view(m, "UILabel")?;
        let font = new_font(15.0, 0.0);
        objc::send(m, label, "setFont:", &[font])?;
        objc::release(m, font)?;
        objc::send(m, label, "setHidden:", &[1])?;
        objc::send(m, obj, "addSubview:", &[label])?;
        props::set_raw(obj, "_titleLabel", label);
    }
    Ok((image, label))
}

fn subtitle_label(m: &mut dyn Machine, obj: Id) -> Result<Id> {
    let mut label = props::get(obj, "_subtitleLabel");
    if label == 0 {
        label = new_view(m, "UILabel")?;
        objc::send(m, label, "setHidden:", &[1])?;
        objc::send(m, obj, "addSubview:", &[label])?;
        props::set_raw(obj, "_subtitleLabel", label);
    }
    Ok(label)
}

fn tint(m: &mut dyn Machine, obj: Id) -> Result<Color> {
    let c = objc::send(m, obj, "tintColor", &[])?;
    Ok(color_value(c).unwrap_or(Color::rgba(0.0, 0.478, 1.0, 1.0)))
}

fn has_text(s: Id) -> bool {
    s != 0 && !foundation::string_value(s).unwrap_or_default().is_empty()
}

fn set_color(m: &mut dyn Machine, obj: Id, sel: &str, c: Option<Color>) -> Result<()> {
    let color = c.map_or(0, new_color);
    objc::send(m, obj, sel, &[color])?;
    if color != 0 {
        objc::release(m, color)?;
    }
    Ok(())
}

/// Shows the button's content for its current state and configuration.
fn update(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let (image_view, label) = parts(m, obj)?;
    let config = props::get(obj, "configuration");
    let (title, attributed, image) = if config != 0 {
        apply_configuration(m, obj, config, label)?;
        (
            props::get(config, "title"),
            props::get(config, "attributedTitle"),
            props::get(config, "image"),
        )
    } else {
        let color = for_state(obj, "titleColor");
        let color = if color != 0 {
            color_value(color)
        } else if props::get(obj, "buttonType") == TYPE_SYSTEM {
            let t = tint(m, obj)?;
            Some(if state(obj) & DISABLED != 0 {
                Color { a: 0.3, ..t }
            } else if state(obj) & HIGHLIGHTED != 0 {
                Color { a: 0.2, ..t }
            } else {
                t
            })
        } else {
            Some(Color::rgba(1.0, 1.0, 1.0, 1.0))
        };
        set_color(m, label, "setTextColor:", color)?;
        // A system button's images are templates in its tint colour.
        if props::get(obj, "buttonType") == TYPE_SYSTEM {
            let (image_view, _) = parts(m, obj)?;
            props::set_raw(image_view, "_templateImages", 1);
        }
        (
            for_state(obj, "title"),
            for_state(obj, "attributedTitle"),
            for_state(obj, "image"),
        )
    };
    if attributed != 0 {
        objc::send(m, label, "setAttributedText:", &[attributed])?;
    } else {
        objc::send(m, label, "setText:", &[title])?;
    }
    objc::send(
        m,
        label,
        "setHidden:",
        &[!(has_text(title) || attributed != 0) as u64],
    )?;
    objc::send(m, image_view, "setImage:", &[image])?;
    objc::send(m, image_view, "setHidden:", &[(image == 0) as u64])?;

    let background = if config != 0 {
        0
    } else {
        for_state(obj, "backgroundImage")
    };
    let mut bg_view = props::get(obj, "_backgroundView");
    if background != 0 && bg_view == 0 {
        bg_view = new_view(m, "UIImageView")?;
        objc::send(m, obj, "insertSubview:atIndex:", &[bg_view, 0])?;
        props::set_raw(obj, "_backgroundView", bg_view);
    }
    if bg_view != 0 {
        objc::send(m, bg_view, "setImage:", &[background])?;
        objc::send(m, bg_view, "setHidden:", &[(background == 0) as u64])?;
    }
    objc::send(m, obj, "setNeedsLayout", &[])?;
    objc::send(m, obj, "invalidateIntrinsicContentSize", &[])?;
    Ok(())
}

/// Colours the title and the button's background from `config`.
fn apply_configuration(m: &mut dyn Machine, obj: Id, config: Id, label: Id) -> Result<()> {
    let style = style_of(props::get(config, "_style"));
    let t = tint(m, obj)?;
    let base_fg = color_value(props::get(config, "baseForegroundColor"));
    let base_bg = color_value(props::get(config, "baseBackgroundColor"));
    let (mut fg, mut bg) = style_colors(style, base_fg, base_bg, t);
    let background = props::get(config, "background");
    if background != 0 {
        if let Some(c) = color_value(props::get(background, "backgroundColor")) {
            bg = Some(c);
        }
    }
    // A disabled button fades its foreground, unless the app chose the
    // colour itself (a configuration updated for the disabled state).
    if state(obj) & DISABLED != 0 && base_fg.is_none() {
        fg = Color {
            a: fg.a * 0.3,
            ..fg
        };
    }
    // Under a dimmed tint (a popover or alert above it) the foreground
    // turns grey at a fifth of its alpha: Firefox's toolbar icons, drawn
    // (24, 14, 48), read (200, 200, 203) over the bar's (245, 245, 249)
    // behind its back-history hint in the iOS 27.2 Simulator.
    if super::image::tint_dimmed(obj) {
        let l = 0.299 * fg.r + 0.587 * fg.g + 0.114 * fg.b;
        fg = Color::rgba(l, l, l, fg.a * 0.2);
    }
    // The image takes the foreground colour, as a template unless it is
    // an always-original one, and that colour is already dimmed.
    let (image_view, _) = parts(m, obj)?;
    props::set_raw(image_view, "_templateImages", 1);
    props::set_raw(image_view, "_configurationTint", 1);
    set_color(m, image_view, "setTintColor:", Some(fg))?;
    let (_, size) = size_metrics(props::get(config, "buttonSize"));
    let mut font = new_font(size, 0.0);
    let transformer = props::get(config, "titleTextAttributesTransformer");
    if transformer != 0 {
        // The transformer gets the default attributes and returns the
        // ones to use.
        let color = new_color(fg);
        let (font_key, color_key) = (
            foundation::static_string("NSFont"),
            foundation::static_string("NSColor"),
        );
        let input =
            foundation::collections::dictionary(m, &[(font_key, font), (color_key, color)])?;
        objc::release(m, color)?;
        crate::blocks::invoke(m, transformer, &[input])?;
        let out = m.x(0);
        if out != 0 {
            if let Some(f) = foundation::collections::lookup(m, out, font_key)? {
                objc::release(m, font)?;
                font = objc::retain(f);
            }
            if let Some(c) = foundation::collections::lookup(m, out, color_key)? {
                if let Some(c) = color_value(c) {
                    fg = c;
                }
            }
        }
    }
    objc::send(m, label, "setFont:", &[font])?;
    objc::release(m, font)?;
    set_color(m, label, "setTextColor:", Some(fg))?;

    let subtitle = props::get(config, "subtitle");
    let attributed_sub = props::get(config, "attributedSubtitle");
    if has_text(subtitle) || attributed_sub != 0 || props::get(obj, "_subtitleLabel") != 0 {
        let sub = subtitle_label(m, obj)?;
        if attributed_sub != 0 {
            objc::send(m, sub, "setAttributedText:", &[attributed_sub])?;
        } else {
            objc::send(m, sub, "setText:", &[subtitle])?;
        }
        let small = new_font((size - 4.0).max(10.0), 0.0);
        objc::send(m, sub, "setFont:", &[small])?;
        objc::release(m, small)?;
        set_color(m, sub, "setTextColor:", Some(fg))?;
        let shown = has_text(subtitle) || attributed_sub != 0;
        objc::send(m, sub, "setHidden:", &[!shown as u64])?;
    }
    set_color(m, obj, "setBackgroundColor:", bg)
}

/// The insets content sits inside: top, left, bottom, right.
fn content_insets(m: &mut dyn Machine, obj: Id) -> Result<[f64; 4]> {
    let config = props::get(obj, "configuration");
    if config != 0 {
        let [t, l, b, r] = config_insets(config);
        return Ok([t, l, b, r]);
    }
    let mut i = edge_insets(obj, "contentEdgeInsets");
    let (_, label) = parts(m, obj)?;
    let titled = !objc::send(m, label, "isHidden", &[])? & 0xff != 0;
    if titled && i == [0.0; 4] {
        // A titled button without insets still pads its title vertically.
        i = [6.0, 0.0, 6.0, 0.0];
    }
    Ok(i)
}

const INSET_KEYS: [&str; 4] = ["top", "left", "bottom", "right"];

fn edge_insets(obj: Id, name: &str) -> [f64; 4] {
    INSET_KEYS.map(|k| props::get_f64(obj, &format!("_{name}.{k}")))
}

fn set_edge_insets(m: &dyn Machine, obj: Id, name: &str) {
    for (i, k) in INSET_KEYS.iter().enumerate() {
        props::set_raw(obj, &format!("_{name}.{k}"), m.d(i).to_bits());
    }
}

fn config_insets(config: Id) -> [f64; 4] {
    if props::get(config, "_customInsets") != 0 {
        INSET_KEYS.map(|k| props::get_f64(config, &format!("_contentInsets.{k}")))
    } else {
        size_metrics(props::get(config, "buttonSize")).0
    }
}

fn fit(m: &mut dyn Machine, view: Id, limit: Size) -> Result<Size> {
    if view == 0 || objc::send(m, view, "isHidden", &[])? & 0xff != 0 {
        return Ok(Size::default());
    }
    objc::send_f(m, view, "sizeThatFits:", &[], &[limit.width, limit.height])?;
    Ok(Size {
        width: m.d(0).ceil(),
        height: m.d(1).ceil(),
    })
}

/// The image size and the title block's size (title plus subtitle).
fn content_sizes(m: &mut dyn Machine, obj: Id, limit: Size) -> Result<(Size, Size)> {
    let (image_view, label) = parts(m, obj)?;
    let image = fit(m, image_view, limit)?;
    let title = fit(m, label, limit)?;
    let sub = fit(m, props::get(obj, "_subtitleLabel"), limit)?;
    let config = props::get(obj, "configuration");
    let pad = if config != 0 && sub.height > 0.0 && title.height > 0.0 {
        props::get_f64(config, "titlePadding")
    } else {
        0.0
    };
    let block = Size {
        width: title.width.max(sub.width),
        height: title.height + pad + sub.height,
    };
    Ok((image, block))
}

fn image_padding_and_placement(obj: Id) -> (f64, u64) {
    let config = props::get(obj, "configuration");
    if config == 0 {
        (0.0, 2)
    } else {
        (
            props::get_f64(config, "imagePadding"),
            props::get(config, "imagePlacement"),
        )
    }
}

fn button_size(m: &mut dyn Machine, obj: Id, limit: Size) -> Result<Size> {
    let [t, l, b, r] = content_insets(m, obj)?;
    let inner = Size {
        width: (limit.width - l - r).max(0.0),
        height: (limit.height - t - b).max(0.0),
    };
    let (image, title) = content_sizes(m, obj, inner)?;
    let (pad, placement) = image_padding_and_placement(obj);
    let content = arrange(
        Rect::new(0.0, 0.0, f64::MAX / 4.0, f64::MAX / 4.0),
        image,
        title,
        pad,
        placement,
        1,
        1,
    );
    let w = content.0.max_x().max(content.1.max_x());
    let h = content.0.max_y().max(content.1.max_y());
    Ok(Size {
        width: w + l + r,
        height: h + t + b,
    })
}

fn layout_button(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let frame = view::view(obj, |v| v.frame);
    let [t, l, b, r] = content_insets(m, obj)?;
    let content = Rect::new(
        l,
        t,
        (frame.width - l - r).max(0.0),
        (frame.height - t - b).max(0.0),
    );
    let (image, title) = content_sizes(
        m,
        obj,
        Size {
            width: content.width,
            height: content.height,
        },
    )?;
    let (pad, placement) = image_padding_and_placement(obj);
    let h_align = props::get(obj, "contentHorizontalAlignment");
    let v_align = props::get(obj, "contentVerticalAlignment");
    let (image_frame, title_frame) =
        arrange(content, image, title, pad, placement, h_align, v_align);
    let (image_view, label) = parts(m, obj)?;
    let shift = |r: Rect, insets: [f64; 4]| {
        let [it, il, ib, ir] = insets;
        Rect::new(
            r.x + (il - ir) / 2.0,
            r.y + (it - ib) / 2.0,
            r.width,
            r.height,
        )
    };
    let image_frame = shift(image_frame, edge_insets(obj, "imageEdgeInsets"));
    let title_frame = shift(title_frame, edge_insets(obj, "titleEdgeInsets"));
    view::set_frame(m, image_view, image_frame)?;
    let sub = props::get(obj, "_subtitleLabel");
    let sub_size = fit(
        m,
        sub,
        Size {
            width: title_frame.width,
            height: title_frame.height,
        },
    )?;
    let title_h = (title_frame.height - sub_size.height).max(0.0);
    let config = props::get(obj, "configuration");
    let pad = if config != 0 && sub_size.height > 0.0 {
        props::get_f64(config, "titlePadding")
    } else {
        0.0
    };
    view::set_frame(
        m,
        label,
        Rect::new(
            title_frame.x,
            title_frame.y,
            title_frame.width,
            title_h - pad,
        ),
    )?;
    if sub != 0 {
        view::set_frame(
            m,
            sub,
            Rect::new(
                title_frame.x,
                title_frame.y + title_h,
                title_frame.width,
                sub_size.height,
            ),
        )?;
    }
    let bg = props::get(obj, "_backgroundView");
    if bg != 0 {
        view::set_frame(m, bg, Rect::new(0.0, 0.0, frame.width, frame.height))?;
    }
    if config != 0 {
        let background = props::get(config, "background");
        let fixed = if background != 0 {
            props::get_f64(background, "cornerRadius")
        } else {
            0.0
        };
        let style = style_of(props::get(config, "_style"));
        let corner = props::get(config, "cornerStyle") as i64;
        let radius = corner_radius(style, corner, fixed, frame.height);
        let layer = objc::send(m, obj, "layer", &[])?;
        if layer != 0 {
            objc::send_f(m, layer, "setCornerRadius:", &[], &[radius])?;
        }
    }
    Ok(())
}

/// Runs the button's configuration update handler, if it has one.
fn run_update_handler(m: &mut dyn Machine, obj: Id) -> Result<()> {
    let handler = props::get(obj, "configurationUpdateHandler");
    if handler == 0 || props::get(obj, "_updating") != 0 {
        return Ok(());
    }
    props::set_raw(obj, "_updating", 1);
    let r = crate::blocks::invoke(m, handler, &[obj]);
    props::set_raw(obj, "_updating", 0);
    r?;
    update(m, obj)
}

/// A new button of `kind` (retained).
fn new_button(m: &mut dyn Machine, cls: Class, kind: u64) -> Result<Id> {
    let b = objc::send(m, cls, "alloc", &[])?;
    let b = objc::send_f(m, b, "initWithFrame:", &[], &[0.0; 4])?;
    props::set_raw(b, "buttonType", kind);
    update(m, b)?;
    Ok(b)
}

fn add_primary_action(m: &mut dyn Machine, obj: Id, action: Id) -> Result<()> {
    if action != 0 {
        // UIControlEventPrimaryActionTriggered.
        objc::send(m, obj, "addAction:forControlEvents:", &[action, 1 << 13])?;
        let title = props::get(action, "title");
        if has_text(title) {
            objc::send(m, obj, "setTitle:forState:", &[title, 0])?;
        }
        let image = props::get(action, "image");
        if image != 0 {
            objc::send(m, obj, "setImage:forState:", &[image, 0])?;
        }
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = foundation::nsobject();
    setup_actions(nsobject);
    setup_background(nsobject);
    setup_configuration(nsobject);

    let Some(control) = objc::class_named("UIControl") else {
        return;
    };
    let button = define_class("UIButton", Some(control), true);
    props::scalars(
        button,
        &[
            ("buttonType", TYPE_CUSTOM),
            ("role", 0),
            ("preferredMenuElementOrder", 0),
            ("changesSelectionAsPrimaryAction", 0),
            ("showsMenuAsPrimaryAction", 0),
            ("automaticallyUpdatesConfiguration", 1),
            ("isHeld", 0),
            ("adjustsImageWhenHighlighted", 1),
            ("adjustsImageWhenDisabled", 1),
            ("showsTouchWhenHighlighted", 0),
            ("_updating", 0),
        ],
    );
    props::objects(
        button,
        &[
            "menu",
            "_imageView",
            "_titleLabel",
            "_subtitleLabel",
            "_backgroundView",
        ],
    );
    props::copies(button, &["configuration", "configurationUpdateHandler"]);
    let mut copies = Vec::new();
    let mut objects = Vec::new();
    for &(kind, copy) in PER_STATE {
        for s in STATES {
            let k: &'static str = Box::leak(key(kind, s).into_boxed_str());
            if copy {
                copies.push(k);
            } else {
                objects.push(k);
            }
        }
    }
    props::copies(button, &copies);
    props::objects(button, &objects);

    for (sel, f) in [
        (
            "buttonWithType:",
            (|m: &mut dyn Machine| {
                let (cls, kind) = (m.x(0), m.x(2));
                let b = new_button(m, cls, kind)?;
                ret(m, objc::autorelease(b))
            }) as HostFn,
        ),
        ("buttonWithType:primaryAction:", |m| {
            let (cls, kind, action) = (m.x(0), m.x(2), m.x(3));
            let b = new_button(m, cls, kind)?;
            add_primary_action(m, b, action)?;
            ret(m, objc::autorelease(b))
        }),
        ("systemButtonWithPrimaryAction:", |m| {
            let (cls, action) = (m.x(0), m.x(2));
            let b = new_button(m, cls, TYPE_SYSTEM)?;
            add_primary_action(m, b, action)?;
            ret(m, objc::autorelease(b))
        }),
        ("systemButtonWithImage:target:action:", |m| {
            let (cls, image, target, action) = (m.x(0), m.x(2), m.x(3), m.x(4));
            let b = new_button(m, cls, TYPE_SYSTEM)?;
            objc::send(m, b, "setImage:forState:", &[image, 0])?;
            if action != 0 {
                // UIControlEventTouchUpInside.
                objc::send(
                    m,
                    b,
                    "addTarget:action:forControlEvents:",
                    &[target, action, 1 << 6],
                )?;
            }
            ret(m, objc::autorelease(b))
        }),
        ("buttonWithConfiguration:primaryAction:", |m| {
            let (cls, config, action) = (m.x(0), m.x(2), m.x(3));
            let b = new_button(m, cls, TYPE_SYSTEM)?;
            add_primary_action(m, b, action)?;
            objc::send(m, b, "setConfiguration:", &[config])?;
            ret(m, objc::autorelease(b))
        }),
    ] {
        cm(button, sel, f);
    }

    for &(kind, _) in PER_STATE {
        let cap = format!("{}{}", kind[..1].to_uppercase(), &kind[1..]);
        let (getter, setter) = if kind == "symbolConfiguration" {
            (
                "preferredSymbolConfigurationForImageInState:".to_owned(),
                "setPreferredSymbolConfiguration:forImageInState:".to_owned(),
            )
        } else {
            (format!("{kind}ForState:"), format!("set{cap}:forState:"))
        };
        im(button, &getter, |m| {
            let (obj, sel, s) = (m.x(0), m.x(1), m.x(2));
            let kind = per_state_kind(sel);
            let v = props::get(obj, &key(kind, nearest_state(s)));
            let v = if v == 0 {
                props::get(obj, &key(kind, 0))
            } else {
                v
            };
            ret(m, v)
        });
        im(button, &setter, |m| {
            let (obj, sel, v, s) = (m.x(0), m.x(1), m.x(2), m.x(3));
            let kind = per_state_kind(sel);
            let k = key(kind, nearest_state(s));
            let copy = PER_STATE.iter().any(|&(n, c)| n == kind && c);
            let v = if copy && v != 0 {
                objc::send(m, v, "copy", &[])?
            } else {
                objc::retain(v)
            };
            let old = props::get(obj, &k);
            props::set_raw(obj, &k, v);
            objc::release(m, old)?;
            update(m, obj)
        });
    }

    for (sel, f) in [
        (
            "initWithFrame:",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let frame = [m.d(0), m.d(1), m.d(2), m.d(3)];
                let control = objc::class_named("UIControl").unwrap_or(0);
                let obj = objc::send_super(m, obj, control, "initWithFrame:", &[], &frame)?;
                if obj != 0 {
                    parts(m, obj)?;
                }
                ret(m, obj)
            }) as HostFn,
        ),
        ("initWithFrame:primaryAction:", |m| {
            let (obj, action) = (m.x(0), m.x(2));
            let frame = [m.d(0), m.d(1), m.d(2), m.d(3)];
            let obj = objc::send_f(m, obj, "initWithFrame:", &[], &frame)?;
            if obj != 0 {
                props::set_raw(obj, "buttonType", TYPE_SYSTEM);
                add_primary_action(m, obj, action)?;
                update(m, obj)?;
            }
            ret(m, obj)
        }),
        ("titleLabel", |m| {
            let obj = m.x(0);
            let (_, label) = parts(m, obj)?;
            ret(m, label)
        }),
        ("imageView", |m| {
            let obj = m.x(0);
            let (image, _) = parts(m, obj)?;
            ret(m, image)
        }),
        ("subtitleLabel", |m| {
            let obj = m.x(0);
            let l = subtitle_label(m, obj)?;
            ret(m, l)
        }),
        ("currentTitle", |m| {
            let obj = m.x(0);
            let config = props::get(obj, "configuration");
            let t = if config != 0 {
                props::get(config, "title")
            } else {
                for_state(obj, "title")
            };
            ret(m, t)
        }),
        ("currentAttributedTitle", |m| {
            let v = for_state(m.x(0), "attributedTitle");
            ret(m, v)
        }),
        ("currentImage", |m| {
            let obj = m.x(0);
            let config = props::get(obj, "configuration");
            let v = if config != 0 {
                props::get(config, "image")
            } else {
                for_state(obj, "image")
            };
            ret(m, v)
        }),
        ("currentBackgroundImage", |m| {
            let v = for_state(m.x(0), "backgroundImage");
            ret(m, v)
        }),
        ("currentTitleShadowColor", |m| {
            let v = for_state(m.x(0), "titleShadowColor");
            ret(m, v)
        }),
        ("currentTitleColor", |m| {
            let obj = m.x(0);
            let (_, label) = parts(m, obj)?;
            let c = objc::send(m, label, "textColor", &[])?;
            ret(m, c)
        }),
        ("setConfiguration:", |m| {
            let (obj, config) = (m.x(0), m.x(2));
            let copy = if config != 0 {
                objc::send(m, config, "copy", &[])?
            } else {
                0
            };
            let old = props::get(obj, "configuration");
            props::set_raw(obj, "configuration", copy);
            objc::release(m, old)?;
            if config == 0 {
                objc::send(m, obj, "setBackgroundColor:", &[0])?;
            }
            update(m, obj)
        }),
        ("setConfigurationUpdateHandler:", |m| {
            let (obj, handler) = (m.x(0), m.x(2));
            let copy = if handler != 0 {
                objc::send(m, handler, "copy", &[])?
            } else {
                0
            };
            let old = props::get(obj, "configurationUpdateHandler");
            props::set_raw(obj, "configurationUpdateHandler", copy);
            objc::release(m, old)?;
            run_update_handler(m, obj)
        }),
        ("setNeedsUpdateConfiguration", |m| {
            let obj = m.x(0);
            objc::send(m, obj, "updateConfiguration", &[]).map(drop)
        }),
        ("updateConfiguration", |m| {
            let obj = m.x(0);
            run_update_handler(m, obj)?;
            update(m, obj)
        }),
        ("setHighlighted:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "isHighlighted", bool_arg(m, 2) as u64);
            state_changed(m, obj)
        }),
        ("setSelected:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "isSelected", bool_arg(m, 2) as u64);
            state_changed(m, obj)
        }),
        ("setEnabled:", |m| {
            let obj = m.x(0);
            props::set_raw(obj, "isEnabled", bool_arg(m, 2) as u64);
            state_changed(m, obj)
        }),
        ("tintColorDidChange", |m| {
            let obj = m.x(0);
            update(m, obj)
        }),
        ("layoutSubviews", |m| {
            let obj = m.x(0);
            layout_button(m, obj)
        }),
        ("sizeThatFits:", |m| {
            let (obj, limit) = (
                m.x(0),
                Size {
                    width: m.d(0),
                    height: m.d(1),
                },
            );
            let s = button_size(m, obj, limit)?;
            ret_size(m, s)
        }),
        ("intrinsicContentSize", |m| {
            let obj = m.x(0);
            let limit = Size {
                width: f64::MAX / 4.0,
                height: f64::MAX / 4.0,
            };
            let s = button_size(m, obj, limit)?;
            ret_size(m, s)
        }),
        ("contentEdgeInsets", |m| {
            let i = edge_insets(m.x(0), "contentEdgeInsets");
            ret_insets(m, i)
        }),
        ("setContentEdgeInsets:", |m| {
            let obj = m.x(0);
            set_edge_insets(m, obj, "contentEdgeInsets");
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("titleEdgeInsets", |m| {
            let i = edge_insets(m.x(0), "titleEdgeInsets");
            ret_insets(m, i)
        }),
        ("setTitleEdgeInsets:", |m| {
            let obj = m.x(0);
            set_edge_insets(m, obj, "titleEdgeInsets");
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
        ("imageEdgeInsets", |m| {
            let i = edge_insets(m.x(0), "imageEdgeInsets");
            ret_insets(m, i)
        }),
        ("setImageEdgeInsets:", |m| {
            let obj = m.x(0);
            set_edge_insets(m, obj, "imageEdgeInsets");
            objc::send(m, obj, "setNeedsLayout", &[]).map(drop)
        }),
    ] {
        im(button, sel, f);
    }
}

fn state_changed(m: &mut dyn Machine, obj: Id) -> Result<()> {
    // Sent, not called, so a subclass's `updateConfiguration` runs: that
    // is where apps restyle a button for its state.
    if props::get(obj, "automaticallyUpdatesConfiguration") != 0 {
        objc::send(m, obj, "setNeedsUpdateConfiguration", &[])?;
    }
    // Also when a subclass's `updateConfiguration` doesn't call super.
    update(m, obj)
}

/// The state a per-state value is kept under: the state itself, or for a
/// combination, its selected, then highlighted, then disabled part.
fn nearest_state(s: u64) -> u64 {
    if STATES.contains(&s) {
        s
    } else if s & SELECTED != 0 {
        SELECTED
    } else if s & HIGHLIGHTED != 0 {
        HIGHLIGHTED
    } else if s & DISABLED != 0 {
        DISABLED
    } else {
        0
    }
}

/// Which per-state value a getter or setter selector is for.
fn per_state_kind(sel: u64) -> &'static str {
    let name = objc::sel_name(sel);
    if name.contains("SymbolConfiguration") {
        return "symbolConfiguration";
    }
    let base = name.trim_start_matches("set");
    PER_STATE
        .iter()
        .map(|&(k, _)| k)
        .filter(|k| {
            base.len() >= k.len()
                && base[..k.len()].eq_ignore_ascii_case(k)
                && base[k.len()..].starts_with(['F', ':'])
        })
        .max_by_key(|k| k.len())
        .unwrap_or("title")
}

fn ret_insets(m: &mut dyn Machine, i: [f64; 4]) -> Result<()> {
    for (n, v) in i.into_iter().enumerate() {
        m.set_d(n, v);
    }
    Ok(())
}

fn setup_configuration(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let config = define_class("UIButtonConfiguration", Some(nsobject), false);
    props::objects(
        config,
        &[
            "background",
            "baseForegroundColor",
            "baseBackgroundColor",
            "image",
            "preferredSymbolConfigurationForImage",
        ],
    );
    props::copies(
        config,
        &[
            "title",
            "attributedTitle",
            "subtitle",
            "attributedSubtitle",
            "symbolContentTransition",
            "imageColorTransformer",
            "activityIndicatorColorTransformer",
            "titleTextAttributesTransformer",
            "subtitleTextAttributesTransformer",
            "indicatorColorTransformer",
        ],
    );
    props::scalars(
        config,
        &[
            ("_style", 0),
            ("_customInsets", 0),
            ("cornerStyle", 0),
            ("buttonSize", 0),
            ("macIdiomStyle", 0),
            ("showsActivityIndicator", 0),
            // NSLineBreakByTruncatingTail.
            ("titleLineBreakMode", 4),
            ("subtitleLineBreakMode", 4),
            ("indicator", 0),
            // NSDirectionalRectEdgeLeading.
            ("imagePlacement", 2),
            ("titleAlignment", 0),
            ("automaticallyUpdateForSelection", 1),
        ],
    );
    props::doubles(config, &[("imagePadding", 0.0), ("titlePadding", 0.0)]);
    for &sel in STYLES {
        cm(config, sel, |m| {
            let (cls, sel) = (m.x(0), m.x(1));
            let name = objc::sel_name(sel);
            let index = STYLES.iter().position(|&s| s == name).unwrap_or(0);
            let c = objc::create_instance(cls);
            props::set_raw(c, "_style", index as u64);
            // A button configuration's background starts with no colour of
            // its own, so the style's base background colour shows (VLC's
            // orange prominent glass play button); the clear
            // configuration's colour is clear.
            let bg = objc::class_named("UIBackgroundConfiguration").unwrap_or(0);
            let bg = objc::send(m, bg, "clearConfiguration", &[])?;
            let bg = objc::send(m, bg, "copy", &[])?;
            props::set_object(m, bg, "backgroundColor", 0)?;
            props::set_raw(c, "background", bg);
            ret(m, objc::autorelease(c))
        });
    }
    for (sel, f) in [
        (
            "copyWithZone:",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let c = objc::create_instance(objc::isa(obj));
                props::copy_all(obj, c);
                // The background is a value too.
                let bg = props::get(c, "background");
                if bg != 0 {
                    let copy = objc::send(m, bg, "copy", &[])?;
                    props::set_raw(c, "background", copy);
                    objc::release(m, bg)?;
                }
                ret(m, c)
            }) as HostFn,
        ),
        ("updatedConfigurationForButton:", |m| {
            let obj = m.x(0);
            let c = objc::send(m, obj, "copy", &[])?;
            ret(m, objc::autorelease(c))
        }),
        ("contentInsets", |m| {
            let i = config_insets(m.x(0));
            ret_insets(m, i)
        }),
        ("setContentInsets:", |m| {
            let obj = m.x(0);
            for (i, k) in INSET_KEYS.iter().enumerate() {
                props::set_raw(obj, &format!("_contentInsets.{k}"), m.d(i).to_bits());
            }
            props::set_raw(obj, "_customInsets", 1);
            Ok(())
        }),
        ("setDefaultContentInsets", |m| {
            props::set_raw(m.x(0), "_customInsets", 0);
            Ok(())
        }),
        ("isEqual:", |m| {
            let (a, b) = (m.x(0), m.x(2));
            ret_bool(m, a == b)
        }),
    ] {
        im(config, sel, f);
    }
}

fn setup_background(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let bg = define_class("UIBackgroundConfiguration", Some(nsobject), false);
    props::objects(
        bg,
        &["customView", "backgroundColor", "image", "strokeColor"],
    );
    props::copies(
        bg,
        &[
            "visualEffect",
            "backgroundColorTransformer",
            "strokeColorTransformer",
        ],
    );
    props::scalars(
        bg,
        &[
            ("edgesAddingLayoutMarginsToBackgroundInsets", 0),
            // UIViewContentModeScaleToFill.
            ("imageContentMode", 0),
        ],
    );
    props::doubles(
        bg,
        &[
            ("cornerRadius", 0.0),
            ("strokeWidth", 0.0),
            ("strokeOutset", 0.0),
        ],
    );
    for sel in [
        "clearConfiguration",
        "listCellConfiguration",
        "listHeaderConfiguration",
        "listFooterConfiguration",
        "listPlainCellConfiguration",
        "listGroupedCellConfiguration",
        "listSidebarCellConfiguration",
    ] {
        cm(bg, sel, |m| {
            let (cls, sel) = (m.x(0), m.x(1));
            let c = objc::create_instance(cls);
            let grouped = matches!(
                objc::sel_name(sel).as_str(),
                "listGroupedCellConfiguration" | "listSidebarCellConfiguration"
            );
            if grouped {
                props::set_raw(c, "cornerRadius", 10.0f64.to_bits());
            }
            // The clear configuration's colour is clear, not unset: an unset
            // colour means the tint colour, which drew VLC's On Air cards on
            // full-width blue bands.
            if objc::sel_name(sel) == "clearConfiguration" {
                let color = objc::class_named("UIColor").unwrap_or(0);
                let clear = objc::send(m, color, "clearColor", &[])?;
                props::set_object(m, c, "backgroundColor", clear)?;
            }
            ret(m, objc::autorelease(c))
        });
    }
    for (sel, f) in [
        (
            "copyWithZone:",
            (|m: &mut dyn Machine| {
                let obj = m.x(0);
                let c = objc::create_instance(objc::isa(obj));
                props::copy_all(obj, c);
                ret(m, c)
            }) as HostFn,
        ),
        ("updatedConfigurationForState:", |m| {
            let obj = m.x(0);
            let c = objc::send(m, obj, "copy", &[])?;
            ret(m, objc::autorelease(c))
        }),
        ("backgroundInsets", |m| {
            let obj = m.x(0);
            let i = INSET_KEYS.map(|k| props::get_f64(obj, &format!("_backgroundInsets.{k}")));
            ret_insets(m, i)
        }),
        ("setBackgroundInsets:", |m| {
            let obj = m.x(0);
            for (i, k) in INSET_KEYS.iter().enumerate() {
                props::set_raw(obj, &format!("_backgroundInsets.{k}"), m.d(i).to_bits());
            }
            Ok(())
        }),
        ("resolvedBackgroundColorForTintColor:", |m| {
            let (obj, tint) = (m.x(0), m.x(2));
            let c = resolve_color(
                m,
                obj,
                "backgroundColor",
                "backgroundColorTransformer",
                tint,
            )?;
            ret(m, c)
        }),
        ("resolvedStrokeColorForTintColor:", |m| {
            let (obj, tint) = (m.x(0), m.x(2));
            let c = resolve_color(m, obj, "strokeColor", "strokeColorTransformer", tint)?;
            ret(m, c)
        }),
    ] {
        im(bg, sel, f);
    }
}

/// A background configuration's colour (the tint colour when unset) passed
/// through its transformer.
fn resolve_color(
    m: &mut dyn Machine,
    obj: Id,
    color: &str,
    transformer: &str,
    tint: Id,
) -> Result<Id> {
    let c = props::get(obj, color);
    let c = if c == 0 { tint } else { c };
    let t = props::get(obj, transformer);
    if t == 0 || c == 0 {
        return Ok(c);
    }
    crate::blocks::invoke(m, t, &[c])?;
    Ok(m.x(0))
}

/// `UIAction`: a title, an image and a handler that gets the action.
fn setup_actions(nsobject: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let element = objc::class_named("UIMenuElement")
        .unwrap_or_else(|| define_class("UIMenuElement", Some(nsobject), false));
    props::copies(element, &["title", "subtitle", "accessibilityIdentifier"]);
    props::objects(element, &["image"]);
    setup_menus(element);
    let action = define_class("UIAction", Some(element), false);
    props::copies(
        action,
        &[
            "title",
            "subtitle",
            "discoverabilityTitle",
            "identifier",
            "handler",
        ],
    );
    props::objects(action, &["image", "selectedImage"]);
    props::scalars(action, &[("attributes", 0), ("state", 0), ("sender", 0)]);
    fn make(
        m: &mut dyn Machine,
        cls: Class,
        title: Id,
        image: Id,
        ident: Id,
        handler: Id,
    ) -> Result<()> {
        let a = objc::create_instance(cls);
        for (k, v) in [
            ("title", title),
            ("identifier", ident),
            ("handler", handler),
        ] {
            if v != 0 {
                let c = objc::send(m, v, "copy", &[])?;
                props::set_raw(a, k, c);
            }
        }
        if image != 0 {
            props::set_raw(a, "image", objc::retain(image));
        }
        ret(m, objc::autorelease(a))
    }
    cm(action, "actionWithHandler:", |m| {
        let (cls, h) = (m.x(0), m.x(2));
        make(m, cls, 0, 0, 0, h)
    });
    cm(action, "actionWithTitle:image:identifier:handler:", |m| {
        let (cls, t, i, id, h) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5));
        make(m, cls, t, i, id, h)
    });
    im(action, "copyWithZone:", |m| {
        let obj = m.x(0);
        let c = objc::create_instance(objc::isa(obj));
        props::copy_all(obj, c);
        ret(m, c)
    });
    im(action, "performWithSender:target:", |m| {
        let (obj, sender) = (m.x(0), m.x(2));
        perform(m, obj, sender)
    });
}

/// `UIMenu`, a titled list of menu elements, and `UIDeferredMenuElement`,
/// whose elements come from a provider when the menu opens. Menus are
/// kept for the controls and bars that carry them; cerise doesn't open
/// them yet, so providers are never asked.
fn setup_menus(element: Class) {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let menu = define_class("UIMenu", Some(element), false);
    props::copies(menu, &["children", "identifier"]);
    props::scalars(menu, &[("options", 0), ("preferredElementSize", 0)]);
    fn make(
        m: &mut dyn Machine,
        cls: Class,
        title: Id,
        image: Id,
        ident: Id,
        options: u64,
        children: Id,
    ) -> Result<Id> {
        let menu = objc::create_instance(cls);
        let title = if title == 0 {
            foundation::static_string("")
        } else {
            title
        };
        let ident = if ident == 0 {
            let n = MENUS.with(|c| {
                let v = c.get() + 1;
                c.set(v);
                v
            });
            foundation::string(&format!("com.apple.menu.dynamic.{n}"))
        } else {
            ident
        };
        let children = if children == 0 {
            foundation::array(&[])
        } else {
            children
        };
        for (k, v) in [
            ("title", title),
            ("identifier", ident),
            ("children", children),
        ] {
            let c = objc::send(m, v, "copy", &[])?;
            props::set_raw(menu, k, c);
        }
        if image != 0 {
            props::set_raw(menu, "image", objc::retain(image));
        }
        props::set_raw(menu, "options", options);
        Ok(objc::autorelease(menu))
    }
    for (sel, f) in [
        (
            "menuWithChildren:",
            (|m: &mut dyn Machine| {
                let (cls, children) = (m.x(0), m.x(2));
                let v = make(m, cls, 0, 0, 0, 0, children)?;
                ret(m, v)
            }) as HostFn,
        ),
        ("menuWithTitle:children:", |m| {
            let (cls, title, children) = (m.x(0), m.x(2), m.x(3));
            let v = make(m, cls, title, 0, 0, 0, children)?;
            ret(m, v)
        }),
        ("menuWithTitle:image:identifier:options:children:", |m| {
            let (cls, t, i, id, o, c) = (m.x(0), m.x(2), m.x(3), m.x(4), m.x(5), m.x(6));
            let v = make(m, cls, t, i, id, o, c)?;
            ret(m, v)
        }),
    ] {
        cm(menu, sel, f);
    }
    for (sel, f) in [
        (
            "menuByReplacingChildren:",
            (|m: &mut dyn Machine| {
                let (obj, children) = (m.x(0), m.x(2));
                let cls = objc::isa(obj);
                let (t, i, id, o) = (
                    props::get(obj, "title"),
                    props::get(obj, "image"),
                    props::get(obj, "identifier"),
                    props::get(obj, "options"),
                );
                let v = make(m, cls, t, i, id, o, children)?;
                ret(m, v)
            }) as HostFn,
        ),
        ("selectedElements", |m| {
            // The children that are on (UIMenuElementStateOn).
            let children = foundation::collections::items(props::get(m.x(0), "children"));
            let on: Vec<Id> = children
                .into_iter()
                .filter(|&c| objc::is_kind_of(c, "UIAction") && props::get(c, "state") == 1)
                .collect();
            ret(m, foundation::array(&on))
        }),
        ("copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        }),
    ] {
        im(menu, sel, f);
    }

    let deferred = define_class("UIDeferredMenuElement", Some(element), false);
    props::copies(deferred, &["_provider"]);
    props::scalars(deferred, &[("_uncached", 0)]);
    for sel in ["elementWithProvider:", "elementWithUncachedProvider:"] {
        cm(deferred, sel, |m| {
            let (cls, sel, provider) = (m.x(0), m.x(1), m.x(2));
            let e = objc::create_instance(cls);
            let p = objc::send(m, provider, "copy", &[])?;
            props::set_raw(e, "_provider", p);
            let uncached = objc::sel_name(sel).contains("Uncached");
            props::set_raw(e, "_uncached", uncached as u64);
            ret(m, objc::autorelease(e))
        });
    }
}

crate::process_local! {
    static MENUS: crate::process::Cell<u64> = const { crate::process::Cell::new(0) };
}

/// Calls an action's handler with the action, its sender set to `sender`.
pub(crate) fn perform(m: &mut dyn Machine, action: Id, sender: Id) -> Result<()> {
    props::set_raw(action, "sender", sender);
    let handler = props::get(action, "handler");
    if handler != 0 {
        crate::blocks::invoke(m, handler, &[action])?;
    }
    props::set_raw(action, "sender", 0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_is_centred_with_the_image_before_the_title() {
        let content = Rect::new(10.0, 5.0, 100.0, 30.0);
        let image = Size {
            width: 20.0,
            height: 20.0,
        };
        let title = Size {
            width: 40.0,
            height: 18.0,
        };
        let (i, t) = arrange(content, image, title, 4.0, 2, 0, 0);
        // 20 + 4 + 40 = 64 wide, centred in 100.
        assert_eq!(i.x, 10.0 + 18.0);
        assert_eq!(t.x, i.max_x() + 4.0);
        assert_eq!(i.y, 5.0 + 5.0);
        assert_eq!(t.y, 5.0 + 6.0);
    }

    #[test]
    fn an_image_on_top_stacks_above_the_title() {
        let content = Rect::new(0.0, 0.0, 100.0, 100.0);
        let image = Size {
            width: 20.0,
            height: 20.0,
        };
        let title = Size {
            width: 40.0,
            height: 18.0,
        };
        let (i, t) = arrange(content, image, title, 2.0, EDGE_TOP, 0, 0);
        assert!(i.max_y() + 2.0 <= t.y + 1e-9);
        assert_eq!(i.x + i.width / 2.0, t.x + t.width / 2.0);
    }

    #[test]
    fn filled_buttons_are_white_on_the_tint() {
        let tint = Color::rgba(0.0, 0.478, 1.0, 1.0);
        let (fg, bg) = style_colors(Style::Filled, None, None, tint);
        assert_eq!(fg, Color::rgba(1.0, 1.0, 1.0, 1.0));
        assert_eq!(bg, Some(tint));
        let (fg, bg) = style_colors(Style::Plain, None, None, tint);
        assert_eq!((fg, bg), (tint, None));
    }

    #[test]
    fn glass_buttons_default_to_capsules() {
        assert_eq!(corner_radius(Style::Glass, 0, 0.0, 44.0), 22.0);
        assert_eq!(corner_radius(Style::Filled, 0, 0.0, 44.0), 8.0);
        assert_eq!(corner_radius(Style::Filled, CORNER_FIXED, 3.0, 44.0), 3.0);
    }

    #[test]
    fn combined_states_fall_back_to_a_single_one() {
        assert_eq!(nearest_state(SELECTED | HIGHLIGHTED), SELECTED);
        assert_eq!(nearest_state(HIGHLIGHTED | DISABLED), HIGHLIGHTED);
        assert_eq!(nearest_state(DISABLED), DISABLED);
    }
}
