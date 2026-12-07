//! List content configurations (iOS 14 and later):
//! `UIListContentConfiguration`, `UIListContentTextProperties` and
//! `UIListContentImageProperties`, and a table view cell's
//! `defaultContentConfiguration` and `contentConfiguration`.
//!
//! A configuration is a value: Swift's `UIListContentConfiguration` struct
//! wraps one of these objects and copies it before changing it, so each
//! copy here is deep. Set on a table view cell, a configuration shows
//! through the cell's own text label, detail label and image view, laid
//! out by the cell style its kind matches: a value cell's secondary text
//! sits at the trailing edge, a subtitle cell's under the text.
//!
//! Sources: Apple's documentation of UIListContentConfiguration
//! (developer.apple.com/documentation/uikit/uilistcontentconfiguration),
//! its `valueCell()`, `subtitleCell()`, `groupedHeader()` and other
//! constructors, UIListContentConfiguration.TextProperties and
//! UITableViewCell.defaultContentConfiguration(); Firefox for iOS's
//! AutoplaySetting and translation settings cells (MPL 2.0), which build
//! their rows this way.

use cerise_abi::{HostFn, Machine, Result};

use super::ret;
use crate::foundation::props;
use crate::objc::{self, Id};

// The configuration kinds: the first three are the table cell styles they
// lay out as (default, value 1, subtitle).
const CELL: u64 = 0;
const VALUE_CELL: u64 = 1;
const SUBTITLE_CELL: u64 = 3;
const PLAIN_HEADER: u64 = 10;
const PLAIN_FOOTER: u64 = 11;
const GROUPED_HEADER: u64 = 12;
const GROUPED_FOOTER: u64 = 13;
const PROMINENT_HEADER: u64 = 14;
const EXTRA_PROMINENT_HEADER: u64 = 15;

/// The fonts and colours each kind starts with: the text's and the
/// secondary text's point size, weight (0 regular, 1 semibold, 2 bold)
/// and colour.
fn defaults(kind: u64) -> [(f64, u8, &'static str); 2] {
    let secondary = (15.0, 0, "secondaryLabelColor");
    match kind {
        VALUE_CELL => [(17.0, 0, "labelColor"), (17.0, 0, "secondaryLabelColor")],
        PLAIN_HEADER => [(17.0, 1, "labelColor"), secondary],
        PLAIN_FOOTER | GROUPED_HEADER | GROUPED_FOOTER => {
            [(13.0, 0, "secondaryLabelColor"), secondary]
        }
        PROMINENT_HEADER => [(20.0, 1, "labelColor"), secondary],
        EXTRA_PROMINENT_HEADER => [(22.0, 2, "labelColor"), secondary],
        _ => [(17.0, 0, "labelColor"), secondary],
    }
}

fn font(m: &mut dyn Machine, size: f64, weight: u8) -> Result<Id> {
    let cls = objc::class_named("UIFont").unwrap_or(0);
    match weight {
        0 => objc::send_f(m, cls, "systemFontOfSize:", &[], &[size]),
        1 => objc::send_f(m, cls, "systemFontOfSize:weight:", &[], &[size, 0.3]),
        _ => objc::send_f(m, cls, "boldSystemFontOfSize:", &[], &[size]),
    }
}

/// New text properties with `font` and the colour `color` names.
fn text_properties(m: &mut dyn Machine, (size, weight, color): (f64, u8, &str)) -> Result<Id> {
    let cls = objc::class_named("UIListContentTextProperties").unwrap_or(0);
    let p = objc::send(m, cls, "new", &[])?;
    let f = font(m, size, weight)?;
    props::set_object(m, p, "font", f)?;
    let colors = objc::class_named("UIColor").unwrap_or(0);
    let c = objc::send(m, colors, color, &[])?;
    props::set_object(m, p, "color", c)?;
    Ok(p)
}

/// A new configuration of `kind`, retained.
fn make(m: &mut dyn Machine, kind: u64) -> Result<Id> {
    let cls = objc::class_named("UIListContentConfiguration").unwrap_or(0);
    let c = objc::send(m, cls, "new", &[])?;
    props::set_raw(c, "_kind", kind);
    let [text, secondary] = defaults(kind);
    for (key, d) in [
        ("textProperties", text),
        ("secondaryTextProperties", secondary),
    ] {
        let p = text_properties(m, d)?;
        props::set_object(m, c, key, p)?;
        objc::release(m, p)?;
    }
    let images = objc::class_named("UIListContentImageProperties").unwrap_or(0);
    let p = objc::send(m, images, "new", &[])?;
    props::set_object(m, c, "imageProperties", p)?;
    objc::release(m, p)?;
    Ok(c)
}

/// A copy of `obj` whose object properties named in `deep` are copies too.
fn copy(m: &mut dyn Machine, obj: Id, deep: &[&str]) -> Result<Id> {
    let cls = objc::isa(obj);
    let c = objc::send(m, cls, "alloc", &[])?;
    let c = objc::send(m, c, "init", &[])?;
    props::copy_all(obj, c);
    for &key in deep {
        let v = props::get(obj, key);
        if v != 0 {
            let v = objc::send(m, v, "copy", &[])?;
            props::set_object(m, c, key, v)?;
            objc::release(m, v)?;
        }
    }
    Ok(c)
}

/// Shows `config` in a table view cell, through its own labels and image
/// view, laid out in the cell style the configuration's kind matches.
pub(crate) fn apply_to_cell(m: &mut dyn Machine, cell: Id, config: Id) -> Result<()> {
    if config == 0 || !objc::is_kind_of(config, "UIListContentConfiguration") {
        return Ok(());
    }
    let kind = props::get(config, "_kind");
    let style = match kind {
        VALUE_CELL => VALUE_CELL,
        SUBTITLE_CELL => SUBTITLE_CELL,
        _ => CELL,
    };
    let has_secondary = ["secondaryText", "secondaryAttributedText"]
        .iter()
        .any(|k| props::get(config, k) != 0);
    // A plain cell configuration with secondary text shows it under the
    // text, as a subtitle cell's does.
    let style = if style == CELL && has_secondary && kind == CELL {
        SUBTITLE_CELL
    } else {
        style
    };
    props::set_raw(cell, "_cellStyle", style);
    let text = objc::send(m, cell, "textLabel", &[])?;
    show_text(m, config, text, "text", "attributedText", "textProperties")?;
    let detail = objc::send(m, cell, "detailTextLabel", &[])?;
    if detail != 0 {
        if style == VALUE_CELL {
            // NSTextAlignmentRight, at the trailing edge.
            objc::send(m, detail, "setTextAlignment:", &[2])?;
        }
        show_text(
            m,
            config,
            detail,
            "secondaryText",
            "secondaryAttributedText",
            "secondaryTextProperties",
        )?;
    }
    let image = props::get(config, "image");
    let image_view = props::get(cell, "_imageView");
    if image != 0 || image_view != 0 {
        let iv = objc::send(m, cell, "imageView", &[])?;
        objc::send(m, iv, "setImage:", &[image])?;
        let tint = props::get(props::get(config, "imageProperties"), "tintColor");
        if tint != 0 {
            objc::send(m, iv, "setTintColor:", &[tint])?;
        }
    }
    objc::send(m, cell, "setNeedsLayout", &[]).map(drop)
}

/// Sets `label` to the configuration's text (attributed text winning, as
/// in UIKit) in its text properties' font, colour and wrapping.
fn show_text(
    m: &mut dyn Machine,
    config: Id,
    label: Id,
    plain: &str,
    attributed: &str,
    properties: &str,
) -> Result<()> {
    let p = props::get(config, properties);
    if p != 0 {
        let font = props::get(p, "font");
        if font != 0 {
            objc::send(m, label, "setFont:", &[font])?;
        }
        let color = props::get(p, "color");
        if color != 0 {
            objc::send(m, label, "setTextColor:", &[color])?;
        }
        let alignment = props::get(p, "alignment");
        // UIListContentTextAlignmentNatural leaves the label's own.
        match alignment {
            1 => objc::send(m, label, "setTextAlignment:", &[1])?,
            2 => objc::send(m, label, "setTextAlignment:", &[3])?,
            _ => 0,
        };
        objc::send(
            m,
            label,
            "setNumberOfLines:",
            &[props::get(p, "numberOfLines")],
        )?;
    }
    let a = props::get(config, attributed);
    if a != 0 {
        objc::send(m, label, "setAttributedText:", &[a])?;
    } else {
        objc::send(m, label, "setText:", &[props::get(config, plain)])?;
    }
    Ok(())
}

pub(crate) fn setup() {
    use objc::{add_class_method as cm, add_method as im, define_class};
    let nsobject = objc::class_named("NSObject").expect("NSObject first");

    let text = objc::class_named("UIListContentTextProperties")
        .unwrap_or_else(|| define_class("UIListContentTextProperties", Some(nsobject), true));
    props::objects(text, &["font", "color", "colorTransformer"]);
    props::scalars(
        text,
        &[
            // UIListContentTextAlignmentNatural.
            ("alignment", 0),
            ("lineBreakMode", 4),
            ("numberOfLines", 0),
            ("adjustsFontSizeToFitWidth", 0),
            ("allowsDefaultTighteningForTruncation", 1),
            ("adjustsFontForContentSizeCategory", 1),
            ("showsExpansionTextWhenTruncated", 0),
            ("transform", 0),
        ],
    );
    props::doubles(text, &[("minimumScaleFactor", 0.0)]);
    im(text, "copyWithZone:", |m| {
        let obj = m.x(0);
        let c = copy(m, obj, &[])?;
        ret(m, c)
    });

    let image = objc::class_named("UIListContentImageProperties")
        .unwrap_or_else(|| define_class("UIListContentImageProperties", Some(nsobject), true));
    props::objects(
        image,
        &[
            "tintColor",
            "tintColorTransformer",
            "preferredSymbolConfiguration",
        ],
    );
    props::scalars(image, &[("accessibilityIgnoresInvertColors", 0)]);
    props::doubles(image, &[("cornerRadius", 0.0)]);
    im(image, "copyWithZone:", |m| {
        let obj = m.x(0);
        let c = copy(m, obj, &[])?;
        ret(m, c)
    });

    let config = objc::class_named("UIListContentConfiguration")
        .unwrap_or_else(|| define_class("UIListContentConfiguration", Some(nsobject), true));
    props::objects(
        config,
        &[
            "image",
            "textProperties",
            "secondaryTextProperties",
            "imageProperties",
        ],
    );
    props::copies(
        config,
        &[
            "text",
            "attributedText",
            "secondaryText",
            "secondaryAttributedText",
        ],
    );
    props::scalars(
        config,
        &[
            ("_kind", CELL),
            ("prefersSideBySideTextAndSecondaryText", 0),
            // UIAxisBoth.
            ("axesPreservingSuperviewLayoutMargins", 3),
        ],
    );
    props::doubles(
        config,
        &[
            ("imageToTextPadding", 16.0),
            ("textToSecondaryTextHorizontalPadding", 8.0),
            ("textToSecondaryTextVerticalPadding", 0.0),
        ],
    );
    macro_rules! kinds {
        ($($sel:literal => $kind:expr),* $(,)?) => {
            $(cm(config, $sel, |m| {
                let c = make(m, $kind)?;
                ret(m, objc::autorelease(c))
            });)*
        };
    }
    kinds! {
        "cellConfiguration" => CELL,
        "subtitleCellConfiguration" => SUBTITLE_CELL,
        "valueCellConfiguration" => VALUE_CELL,
        "sidebarCellConfiguration" => CELL,
        "sidebarSubtitleCellConfiguration" => SUBTITLE_CELL,
        "accompaniedSidebarCellConfiguration" => CELL,
        "accompaniedSidebarSubtitleCellConfiguration" => SUBTITLE_CELL,
        "plainHeaderConfiguration" => PLAIN_HEADER,
        "plainFooterConfiguration" => PLAIN_FOOTER,
        "groupedHeaderConfiguration" => GROUPED_HEADER,
        "groupedFooterConfiguration" => GROUPED_FOOTER,
        "sidebarHeaderConfiguration" => PLAIN_HEADER,
        "headerConfiguration" => PLAIN_HEADER,
        "footerConfiguration" => PLAIN_FOOTER,
        "prominentInsetGroupedHeaderConfiguration" => PROMINENT_HEADER,
        "extraProminentInsetGroupedHeaderConfiguration" => EXTRA_PROMINENT_HEADER,
    }
    let copy_config: HostFn = |m| {
        let obj = m.x(0);
        let c = copy(
            m,
            obj,
            &[
                "textProperties",
                "secondaryTextProperties",
                "imageProperties",
            ],
        )?;
        ret(m, c)
    };
    im(config, "copyWithZone:", copy_config);
    // The configuration a state would give: the same, as it doesn't vary
    // with state here.
    im(config, "updatedConfigurationForState:", |m| {
        let obj = m.x(0);
        let c = objc::send(m, obj, "copy", &[])?;
        ret(m, objc::autorelease(c))
    });

    let cell = objc::class_named("UITableViewCell").expect("UITableViewCell first");
    im(cell, "defaultContentConfiguration", |m| {
        let kind = match props::get(m.x(0), "_cellStyle") {
            VALUE_CELL | 2 => VALUE_CELL,
            SUBTITLE_CELL => SUBTITLE_CELL,
            _ => CELL,
        };
        let c = make(m, kind)?;
        ret(m, objc::autorelease(c))
    });
    im(cell, "setContentConfiguration:", |m| {
        let (obj, config) = (m.x(0), m.x(2));
        let copy = if config != 0 {
            objc::send(m, config, "copy", &[])?
        } else {
            0
        };
        props::set_object(m, obj, "contentConfiguration", copy)?;
        if copy != 0 {
            objc::release(m, copy)?;
        }
        apply_to_cell(m, obj, copy)
    });
}
