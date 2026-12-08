//! Visual effects: `UIBlurEffect`, `UIVibrancyEffect`, the Liquid Glass
//! effects (`UIGlassEffect`, `UIGlassContainerEffect`) and the
//! `UIVisualEffectView` that shows them.
//!
//! cerise draws no live blur. An effect view is filled with a flat colour
//! close to how its material looks over a light background, so bars and
//! panels built on materials keep their shape and contrast. Vibrancy and
//! glass containers only group other effects and add no fill of their own.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use super::style::{self, new_color};
use crate::foundation::props;
use crate::graphics::Color;
use crate::objc::{self, Id};

/// What an effect fills its view with.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fill {
    None,
    /// A grey level (0 black, 1 white) at an opacity.
    Grey(f64, f64),
    /// The glass effect's tint colour at the glass opacity.
    Tint(f64),
}

/// The fill of a `UIBlurEffectStyle`.
fn blur_fill(style: u64) -> Fill {
    match style {
        // ExtraLight, Light, Prominent.
        0 => Fill::Grey(0.97, 0.9),
        1 | 5 => Fill::Grey(0.97, 0.8),
        // Dark.
        2 => Fill::Grey(0.11, 0.8),
        // Ultra thin, thin, regular, thick and chrome materials, in the
        // trait's (light) appearance and then explicitly light or dark.
        6 | 11 => Fill::Grey(0.97, 0.45),
        7 | 12 => Fill::Grey(0.97, 0.65),
        8 | 13 | 4 => Fill::Grey(0.97, 0.8),
        9 | 14 => Fill::Grey(0.97, 0.9),
        10 | 15 => Fill::Grey(0.97, 0.85),
        16 => Fill::Grey(0.11, 0.45),
        17 => Fill::Grey(0.11, 0.65),
        18 => Fill::Grey(0.11, 0.8),
        19 => Fill::Grey(0.11, 0.9),
        20 => Fill::Grey(0.11, 0.85),
        _ => Fill::Grey(0.97, 0.8),
    }
}

/// The fill of a `UIBlurEffectStyle` under the dark appearance: the
/// styles that follow the trait collection (regular, prominent and the
/// system materials) take their dark variants; the others keep theirs.
fn dark_blur_fill(style: u64) -> Fill {
    match style {
        4 | 5 => blur_fill(18),
        6..=10 => blur_fill(style + 10),
        _ => blur_fill(style),
    }
}

/// Untinted glass under the dark appearance: the same white sheen, much
/// fainter. Firefox's private tab tray, in the iOS 27.2 Simulator, shows
/// its regular glass selector bar and buttons over its (24,14,48)
/// background as (57,44,87): about 13% white over the saturated backdrop.
fn dark_glass_fill(style: u64, tinted: bool) -> Fill {
    match glass_fill(style, tinted) {
        Fill::Grey(w, _) => Fill::Grey(w, if style == 1 { 0.04 } else { 0.13 }),
        f => f,
    }
}

/// How a `UIBlurEffect` blurs what is behind it: the blur's standard
/// deviation in points and the saturation it multiplies the backdrop's
/// by. Firefox's tab close button (24pt, `systemUltraThinMaterialDark`)
/// shows an even grey over the Amazon logo in the iOS 27.2 Simulator, so
/// the blur spans the whole button.
const BLUR_BACKDROP: (f64, f64) = (10.0, 1.8);

/// How Liquid Glass blurs what is behind it, by `UIGlassEffectStyle`
/// (regular, then clear): the blur's standard deviation in points and the
/// saturation it multiplies the backdrop's by. Regular glass hides text
/// behind it; clear glass leaves its shapes visible. Matched by eye to
/// the iOS 27.2 Simulator (conformance's hello-glass).
pub(crate) fn glass_backdrop(style: u64) -> (f64, f64) {
    if style == 1 {
        (2.5, 1.3)
    } else {
        (7.0, 1.5)
    }
}

/// The fill of a `UIGlassEffectStyle` (regular, then clear), over the
/// blurred backdrop.
fn glass_fill(style: u64, tinted: bool) -> Fill {
    // A tint shows almost solid on regular glass, as in the Simulator.
    let clear = style == 1;
    if tinted {
        Fill::Tint(if clear { 0.5 } else { 0.85 })
    } else {
        Fill::Grey(1.0, if clear { 0.08 } else { 0.3 })
    }
}

/// Tinted glass: the glass keeps its opacity, and its colour runs from
/// the glass's white to the tint as the tint grows opaque. A clear tint
/// gives plain glass; an opaque one gives the tint at the glass opacity.
fn tinted_glass(tint: Color, glass: f64) -> Color {
    let mix = |c: f64| tint.a * c + (1.0 - tint.a);
    Color::rgba(mix(tint.r), mix(tint.g), mix(tint.b), glass)
}

/// Whether a glass effect has a tint that shows: a clear tint (Firefox's
/// `layerGlassTintNova` in its light theme) leaves plain glass.
fn glass_tinted(effect: Id) -> bool {
    let tint = props::get(effect, "tintColor");
    tint != 0 && style::color_value(tint).is_none_or(|c| c.a > 0.0)
}

fn fill_of(effect: Id, dark: bool) -> Fill {
    if effect == 0 {
        return Fill::None;
    }
    let name = objc::class_name(objc::isa(effect));
    let style = props::get(effect, "style");
    match (name.as_str(), dark) {
        ("UIBlurEffect", false) => blur_fill(style),
        ("UIBlurEffect", true) => dark_blur_fill(style),
        ("UIGlassEffect", false) => glass_fill(style, glass_tinted(effect)),
        ("UIGlassEffect", true) => dark_glass_fill(style, glass_tinted(effect)),
        _ => Fill::None,
    }
}

/// Fills `view` to look like `effect`.
fn apply(m: &mut dyn Machine, view: Id, effect: Id) -> Result<()> {
    // Glass blurs what is behind it; other effects keep their flat fill.
    let layer = objc::send(m, view, "layer", &[])?;
    if layer != 0 {
        let glass = effect != 0 && objc::class_name(objc::isa(effect)) == "UIGlassEffect";
        let blur_effect = effect != 0 && objc::class_name(objc::isa(effect)) == "UIBlurEffect";
        let (blur, saturation) = if glass {
            glass_backdrop(props::get(effect, "style"))
        } else if blur_effect {
            BLUR_BACKDROP
        } else {
            (0.0, 1.0)
        };
        props::set_raw(layer, "_backdropBlur", blur.to_bits());
        props::set_raw(layer, "_backdropSaturation", saturation.to_bits());
        props::set_raw(layer, "_glassRim", glass as u64);
    }
    // The view draws with the dark fill where it is under the dark
    // appearance (`overrideUserInterfaceStyle`), which can change after
    // the effect is set.
    if layer != 0 {
        let dark = match (fill_of(effect, false), fill_of(effect, true)) {
            (light, Fill::Grey(w, a)) if light != Fill::Grey(w, a) => {
                new_color(Color::rgba(w, w, w, a))
            }
            _ => 0,
        };
        props::set_object(m, layer, "_darkBackgroundColor", dark)?;
        if dark != 0 {
            objc::release(m, dark)?;
        }
    }
    let color = match fill_of(effect, false) {
        Fill::None => 0,
        Fill::Grey(w, a) => new_color(Color::rgba(w, w, w, a)),
        Fill::Tint(a) => {
            let tint = props::get(effect, "tintColor");
            match style::color_value(tint) {
                Some(c) => new_color(tinted_glass(c, a)),
                None => {
                    let c = objc::send_f(m, tint, "colorWithAlphaComponent:", &[], &[a])?;
                    objc::send(m, view, "setBackgroundColor:", &[c])?;
                    return Ok(());
                }
            }
        }
    };
    objc::send(m, view, "setBackgroundColor:", &[color])?;
    if color != 0 {
        objc::release(m, color)?;
    }
    Ok(())
}

/// A new effect of class `cls` with `style`.
fn effect(m: &mut dyn Machine, cls: Id, style: u64) -> Result<()> {
    let e = objc::send(m, cls, "new", &[])?;
    props::set_raw(e, "style", style);
    ret(m, objc::autorelease(e))
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = crate::foundation::nsobject();
    let base = define_class("UIVisualEffect", Some(nsobject), false);
    // Effects are immutable once made, except the glass effect's
    // properties; copies share nothing that changes afterwards.
    im(base, "copyWithZone:", |m| {
        let (obj, cls) = (m.x(0), objc::isa(m.x(0)));
        let copy = objc::send(m, cls, "new", &[])?;
        props::copy_all(obj, copy);
        ret(m, copy)
    });
    cm(base, "effectCompositedWithEffects:", |m| {
        // The view shows the last effect that draws a fill.
        let list = crate::foundation::items(m.x(2));
        let last = list
            .iter()
            .rev()
            .copied()
            .find(|&e| fill_of(e, false) != Fill::None)
            .or_else(|| list.last().copied());
        match last {
            Some(e) => {
                let copy = objc::send(m, e, "copy", &[])?;
                ret(m, objc::autorelease(copy))
            }
            None => {
                let cls = m.x(0);
                effect(m, cls, 0)
            }
        }
    });
    props::scalars(base, &[("style", 0)]);

    let blur = define_class("UIBlurEffect", Some(base), false);
    cm(blur, "effectWithStyle:", |m| {
        let (cls, style) = (m.x(0), m.x(2));
        effect(m, cls, style)
    });

    let vibrancy = define_class("UIVibrancyEffect", Some(base), false);
    props::objects(vibrancy, &["blurEffect"]);
    for (sel, f) in [
        (
            "effectForBlurEffect:",
            (|m: &mut dyn Machine| {
                let (cls, b) = (m.x(0), m.x(2));
                vibrancy_effect(m, cls, b, 0)
            }) as HostFn,
        ),
        ("effectForBlurEffect:style:", |m| {
            let (cls, b, style) = (m.x(0), m.x(2), m.x(3));
            vibrancy_effect(m, cls, b, style)
        }),
    ] {
        cm(vibrancy, sel, f);
    }

    let glass = define_class("UIGlassEffect", Some(base), false);
    cm(glass, "effectWithStyle:", |m| {
        let (cls, style) = (m.x(0), m.x(2));
        effect(m, cls, style)
    });
    props::scalars(glass, &[("interactive", 0)]);
    props::copies(glass, &["tintColor"]);
    im(glass, "isInteractive", |m| {
        let v = props::get(m.x(0), "interactive");
        ret(m, v)
    });

    let container = define_class("UIGlassContainerEffect", Some(base), false);
    props::doubles(container, &[("spacing", 0.0)]);

    let Some(uiview) = objc::class_named("UIView") else {
        return;
    };
    let view = define_class("UIVisualEffectView", Some(uiview), true);
    // The content view a nib archives inside a visual effect view.
    define_class("_UIVisualEffectContentView", Some(uiview), false);
    props::objects(view, &["_contentView"]);
    props::copies(view, &["_effect"]);
    im(view, "initWithEffect:", |m| {
        let (obj, e) = (m.x(0), m.x(2));
        let obj = objc::send_f(m, obj, "initWithFrame:", &[], &[0.0; 4])?;
        if obj != 0 {
            objc::send(m, obj, "setEffect:", &[e])?;
        }
        ret(m, obj)
    });
    im(view, "effect", |m| {
        let e = props::get(m.x(0), "_effect");
        ret(m, e)
    });
    im(view, "setEffect:", |m| {
        let (obj, e) = (m.x(0), m.x(2));
        let copy = if e == 0 {
            0
        } else {
            objc::send(m, e, "copy", &[])?
        };
        let old = props::get(obj, "_effect");
        props::set_raw(obj, "_effect", copy);
        objc::release(m, old)?;
        apply(m, obj, copy)
    });
    im(view, "contentView", |m| {
        let obj = m.x(0);
        let existing = props::get(obj, "_contentView");
        if existing != 0 {
            return ret(m, existing);
        }
        // A view from a nib brings its content view as a subview.
        let from_nib = super::view::view(obj, |v| v.subviews.clone())
            .into_iter()
            .find(|&v| objc::is_kind_of(v, "_UIVisualEffectContentView"));
        if let Some(content) = from_nib {
            props::set_raw(obj, "_contentView", objc::retain(content));
            return ret(m, content);
        }
        let b = super::view::view(obj, |v| v.frame);
        let cls = objc::class_named("UIView").unwrap_or(0);
        let content = objc::send(m, cls, "alloc", &[])?;
        let content = objc::send_f(
            m,
            content,
            "initWithFrame:",
            &[],
            &[0.0, 0.0, b.width, b.height],
        )?;
        // UIViewAutoresizingFlexibleWidth | FlexibleHeight.
        objc::send(m, content, "setAutoresizingMask:", &[18])?;
        objc::send(m, obj, "addSubview:", &[content])?;
        props::set_raw(obj, "_contentView", content);
        ret(m, content)
    });
}

fn vibrancy_effect(m: &mut dyn Machine, cls: Id, blur: Id, style: u64) -> Result<()> {
    let e = objc::send(m, cls, "new", &[])?;
    props::set_raw(e, "style", style);
    if blur != 0 {
        props::set_raw(e, "blurEffect", objc::retain(blur));
    }
    ret(m, objc::autorelease(e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn materials_get_lighter_as_they_thin() {
        let alpha = |s| match blur_fill(s) {
            Fill::Grey(_, a) => a,
            _ => 0.0,
        };
        assert!(alpha(6) < alpha(7));
        assert!(alpha(7) < alpha(8));
        assert!(alpha(8) < alpha(9));
        assert_eq!(glass_fill(1, false), Fill::Grey(1.0, 0.08));
        assert_eq!(glass_fill(0, true), Fill::Tint(0.85));
    }

    #[test]
    fn regular_glass_blurs_more_than_clear() {
        let (regular, clear) = (glass_backdrop(0), glass_backdrop(1));
        assert!(regular.0 > clear.0);
        assert!(regular.1 >= 1.0 && clear.1 >= 1.0);
    }

    #[test]
    fn a_clear_tint_leaves_plain_glass() {
        let clear = tinted_glass(Color::rgba(0.0, 0.0, 0.0, 0.0), 0.7);
        assert_eq!((clear.r, clear.g, clear.b, clear.a), (1.0, 1.0, 1.0, 0.7));
        let red = tinted_glass(Color::rgba(1.0, 0.0, 0.0, 1.0), 0.7);
        assert_eq!((red.r, red.g, red.b, red.a), (1.0, 0.0, 0.0, 0.7));
        let half = tinted_glass(Color::rgba(0.0, 0.0, 0.0, 0.5), 0.2);
        assert_eq!((half.r, half.a), (0.5, 0.2));
    }
}
