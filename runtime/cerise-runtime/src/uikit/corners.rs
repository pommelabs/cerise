//! Corner configurations (iOS 26): `UICornerRadius`, `UICornerConfiguration`
//! and `-[UIView setCornerConfiguration:]`, which Liquid Glass views use for
//! their capsule and rounded shapes.
//!
//! Written from Apple's UIKit documentation. A configuration is resolved
//! when it is set: fixed radii are kept as they are, a container-concentric
//! radius uses its minimum (cerise doesn't look for a container), and a
//! capsule's radius follows the view's size when its layer is drawn.

use cerise_abi::{Machine, Result};

use super::{ret, ret_f};
use crate::foundation::props;
use crate::objc::{self, Id};

/// `_kind` of a configuration, copied to the view's layer as `_cornerKind`.
pub(crate) const KIND_CAPSULE: u64 = 1;
pub(crate) const KIND_CORNERS: u64 = 2;

/// The corner keys a layer reads, in its drawing order: top-left,
/// top-right, bottom-right, bottom-left.
pub(crate) const CORNER_KEYS: [&str; 4] = ["_cornerTL", "_cornerTR", "_cornerBR", "_cornerBL"];

fn set_f(obj: Id, key: &str, v: f64) {
    props::set_raw(obj, key, v.to_bits());
}

/// A `UICornerRadius`'s radius in points, or `None` for nil.
fn radius_of(r: Id) -> Option<f64> {
    (r != 0).then(|| props::get_f64(r, "_radius"))
}

fn new_radius(m: &mut dyn Machine, cls: Id, radius: f64) -> Result<()> {
    let r = objc::send(m, cls, "new", &[])?;
    set_f(r, "_radius", radius.max(0.0));
    ret(m, objc::autorelease(r))
}

/// A configuration of `kind` with corner radii (nil corners are square).
fn new_config(
    m: &mut dyn Machine,
    cls: Id,
    kind: u64,
    max: f64,
    corners: [Option<f64>; 4],
) -> Result<()> {
    let c = objc::send(m, cls, "new", &[])?;
    props::set_raw(c, "_kind", kind);
    set_f(c, "_max", max);
    for (key, r) in CORNER_KEYS.iter().zip(corners) {
        set_f(c, key, r.unwrap_or(0.0));
    }
    ret(m, objc::autorelease(c))
}

/// Gives `view`'s layer the corners `config` describes.
fn apply(m: &mut dyn Machine, view: Id, config: Id) -> Result<()> {
    let layer = objc::send(m, view, "layer", &[])?;
    if layer == 0 {
        return Ok(());
    }
    let kind = if config == 0 {
        0
    } else {
        props::get(config, "_kind")
    };
    props::set_raw(layer, "_cornerKind", kind);
    if config != 0 {
        set_f(layer, "_capsuleMax", props::get_f64(config, "_max"));
        for key in CORNER_KEYS {
            set_f(layer, key, props::get_f64(config, key));
        }
    }
    Ok(())
}

/// The radii a layer's corner configuration gives a `width` x `height`
/// rectangle, or `None` when it has none.
pub(crate) fn layer_radii(layer: Id, width: f64, height: f64) -> Option<[f64; 4]> {
    match props::get(layer, "_cornerKind") {
        KIND_CAPSULE => {
            let max = props::get_f64(layer, "_capsuleMax");
            let r = width.min(height) / 2.0;
            Some([if max > 0.0 { r.min(max) } else { r }; 4])
        }
        KIND_CORNERS => {
            let half = width.min(height) / 2.0;
            Some(CORNER_KEYS.map(|k| props::get_f64(layer, k).min(half)))
        }
        _ => None,
    }
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = crate::foundation::nsobject();

    let radius = define_class("UICornerRadius", Some(nsobject), false);
    cm(radius, "fixedRadius:", |m| {
        let (cls, r) = (m.x(0), m.d(0));
        new_radius(m, cls, r)
    });
    cm(radius, "containerConcentricRadius", |m| {
        let cls = m.x(0);
        new_radius(m, cls, 0.0)
    });
    cm(radius, "containerConcentricRadiusWithMinimum:", |m| {
        let (cls, r) = (m.x(0), m.d(0));
        new_radius(m, cls, r)
    });

    let config = define_class("UICornerConfiguration", Some(nsobject), false);
    for cls in [radius, config] {
        // Both are immutable: a copy is the same object.
        im(cls, "copyWithZone:", |m| {
            let obj = objc::retain(m.x(0));
            ret(m, obj)
        });
    }
    cm(config, "capsuleConfiguration", |m| {
        let cls = m.x(0);
        new_config(m, cls, KIND_CAPSULE, 0.0, [None; 4])
    });
    cm(config, "capsuleConfigurationWithMaximumRadius:", |m| {
        let (cls, max) = (m.x(0), m.d(0));
        new_config(m, cls, KIND_CAPSULE, max, [None; 4])
    });
    for sel in [
        "configurationWithRadius:",
        "configurationWithUniformRadius:",
    ] {
        cm(config, sel, |m| {
            let (cls, r) = (m.x(0), radius_of(m.x(2)));
            new_config(m, cls, KIND_CORNERS, 0.0, [r; 4])
        });
    }
    cm(
        config,
        "configurationWithTopLeftRadius:topRightRadius:bottomLeftRadius:bottomRightRadius:",
        |m| {
            let cls = m.x(0);
            let [tl, tr, bl, br] = [m.x(2), m.x(3), m.x(4), m.x(5)].map(radius_of);
            new_config(m, cls, KIND_CORNERS, 0.0, [tl, tr, br, bl])
        },
    );
    cm(
        config,
        "configurationWithUniformTopRadius:uniformBottomRadius:",
        |m| {
            let cls = m.x(0);
            let (top, bottom) = (radius_of(m.x(2)), radius_of(m.x(3)));
            new_config(m, cls, KIND_CORNERS, 0.0, [top, top, bottom, bottom])
        },
    );
    cm(
        config,
        "configurationWithUniformLeftRadius:uniformRightRadius:",
        |m| {
            let cls = m.x(0);
            let (left, right) = (radius_of(m.x(2)), radius_of(m.x(3)));
            new_config(m, cls, KIND_CORNERS, 0.0, [left, right, right, left])
        },
    );
    cm(
        config,
        "configurationWithUniformTopRadius:bottomLeftRadius:bottomRightRadius:",
        |m| {
            let cls = m.x(0);
            let [top, bl, br] = [m.x(2), m.x(3), m.x(4)].map(radius_of);
            new_config(m, cls, KIND_CORNERS, 0.0, [top, top, br, bl])
        },
    );
    cm(
        config,
        "configurationWithUniformBottomRadius:topLeftRadius:topRightRadius:",
        |m| {
            let cls = m.x(0);
            let [bottom, tl, tr] = [m.x(2), m.x(3), m.x(4)].map(radius_of);
            new_config(m, cls, KIND_CORNERS, 0.0, [tl, tr, bottom, bottom])
        },
    );
    cm(
        config,
        "configurationWithUniformLeftRadius:topRightRadius:bottomRightRadius:",
        |m| {
            let cls = m.x(0);
            let [left, tr, br] = [m.x(2), m.x(3), m.x(4)].map(radius_of);
            new_config(m, cls, KIND_CORNERS, 0.0, [left, tr, br, left])
        },
    );
    cm(
        config,
        "configurationWithUniformRightRadius:topLeftRadius:bottomLeftRadius:",
        |m| {
            let cls = m.x(0);
            let [right, tl, bl] = [m.x(2), m.x(3), m.x(4)].map(radius_of);
            new_config(m, cls, KIND_CORNERS, 0.0, [tl, right, right, bl])
        },
    );

    let Some(uiview) = objc::class_named("UIView") else {
        return;
    };
    im(uiview, "setCornerConfiguration:", |m| {
        let (view, config) = (m.x(0), m.x(2));
        props::set_object(m, view, "_cornerConfiguration", config)?;
        apply(m, view, config)
    });
    im(uiview, "cornerConfiguration", |m| {
        let config = props::get(m.x(0), "_cornerConfiguration");
        ret(m, config)
    });
    im(uiview, "effectiveRadiusForCorner:", |m| {
        let (view, corner) = (m.x(0), m.x(2));
        let layer = objc::send(m, view, "layer", &[])?;
        let (w, h) = crate::quartzcore::layer::bounds_size(layer);
        let radii = layer_radii(layer, w, h).unwrap_or([props::get_f64(layer, "cornerRadius"); 4]);
        // UIRectCorner: top-left 1, top-right 2, bottom-left 4, bottom-right 8.
        let r = match corner {
            1 => radii[0],
            2 => radii[1],
            8 => radii[2],
            4 => radii[3],
            _ => radii.iter().cloned().fold(0.0, f64::max),
        };
        ret_f(m, r)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capsules_round_the_short_side() {
        let layer = 0x5eed_0001;
        props::set_raw(layer, "_cornerKind", KIND_CAPSULE);
        set_f(layer, "_capsuleMax", 0.0);
        assert_eq!(layer_radii(layer, 120.0, 44.0), Some([22.0; 4]));
        set_f(layer, "_capsuleMax", 10.0);
        assert_eq!(layer_radii(layer, 120.0, 44.0), Some([10.0; 4]));
    }

    #[test]
    fn corners_are_at_most_half_the_short_side() {
        let layer = 0x5eed_0002;
        props::set_raw(layer, "_cornerKind", KIND_CORNERS);
        for (k, r) in CORNER_KEYS.iter().zip([4.0, 50.0, 0.0, 8.0]) {
            set_f(layer, k, r);
        }
        assert_eq!(layer_radii(layer, 100.0, 60.0), Some([4.0, 30.0, 0.0, 8.0]));
        props::set_raw(layer, "_cornerKind", 0);
        assert_eq!(layer_radii(layer, 100.0, 60.0), None);
    }
}
