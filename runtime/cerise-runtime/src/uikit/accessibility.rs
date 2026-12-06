//! The UIAccessibility functions: the user's accessibility settings, which
//! are all at their defaults, and notifications to assistive technology,
//! which has nothing listening.

use cerise_abi::{HostFn, Machine, Result};

use super::{ret, ret_rect, view};

fn no(m: &mut dyn Machine) -> Result<()> {
    ret(m, 0)
}

fn yes(m: &mut dyn Machine) -> Result<()> {
    ret(m, 1)
}

/// `CGRect UIAccessibilityConvertFrameToScreenCoordinates(CGRect, UIView *)`.
fn convert_frame(m: &mut dyn Machine) -> Result<()> {
    let (r, v) = (super::rect_arg(m, 0), m.x(0));
    let o = view::bounds_origin_on_screen(v);
    ret_rect(m, r.offset(o.x, o.y))
}

pub(crate) fn functions() -> Vec<(&'static str, HostFn)> {
    let mut v: Vec<(&'static str, HostFn)> = [
        "_UIAccessibilityIsBoldTextEnabled",
        "_UIAccessibilityIsGrayscaleEnabled",
        "_UIAccessibilityIsInvertColorsEnabled",
        "_UIAccessibilityIsReduceMotionEnabled",
        "_UIAccessibilityIsReduceTransparencyEnabled",
        "_UIAccessibilityIsVoiceOverRunning",
        "_UIAccessibilityIsSwitchControlRunning",
        "_UIAccessibilityIsAssistiveTouchRunning",
        "_UIAccessibilityIsClosedCaptioningEnabled",
        "_UIAccessibilityIsMonoAudioEnabled",
        "_UIAccessibilityIsSpeakSelectionEnabled",
        "_UIAccessibilityIsSpeakScreenEnabled",
        "_UIAccessibilityIsGuidedAccessEnabled",
        "_UIAccessibilityIsOnOffSwitchLabelsEnabled",
        "_UIAccessibilityDarkerSystemColorsEnabled",
        "_UIAccessibilityButtonShapesEnabled",
        "_UIAccessibilityPrefersCrossFadeTransitions",
        "_UIAccessibilityShouldDifferentiateWithoutColor",
        "_UIAccessibilityFocusedElement",
    ]
    .into_iter()
    .map(|n| (n, no as HostFn))
    .collect();
    v.extend([
        ("_UIAccessibilityIsVideoAutoplayEnabled", yes as HostFn),
        ("_UIAccessibilityIsShakeToUndoEnabled", yes),
        ("_UIAccessibilityPostNotification", |_| Ok(())),
        (
            "_UIAccessibilityConvertFrameToScreenCoordinates",
            convert_frame,
        ),
        // The Accessibility framework's Swift API, `AccessibilitySettings`:
        // static getters.
        (
            "_$sSo21AccessibilitySettingsV0A0E21animatedImagesEnabledSbvgZ",
            yes,
        ),
        (
            "_$sSo21AccessibilitySettingsV0A0E40prefersNonBlinkingTextInsertionIndicatorSbvgZ",
            no,
        ),
        (
            "_$sSo21AccessibilitySettingsV0A0E42animatedImagesEnabledDidChangeNotificationSo18NSNotificationNameavgZ",
            // A notification name is an NSString, returned +1.
            |m| {
                let s = crate::foundation::new_string("AXAnimatedImagesEnabledDidChangeNotification");
                m.set_x(0, s);
                Ok(())
            },
        ),
    ]);
    v
}

/// The UIAccessibility informal protocol on NSObject: stored values that
/// assistive technologies would read.
pub(crate) fn setup() {
    use crate::foundation::props;
    let nsobject = crate::foundation::nsobject();
    props::scalars(
        nsobject,
        &[
            ("isAccessibilityElement", 0),
            ("accessibilityTraits", 0),
            ("accessibilityElementsHidden", 0),
            ("accessibilityViewIsModal", 0),
            ("shouldGroupAccessibilityChildren", 0),
            ("accessibilityContainerType", 0),
            ("accessibilityNavigationStyle", 0),
            ("accessibilityRespondsToUserInteraction", 0),
            ("accessibilityIgnoresInvertColors", 0),
            ("accessibilityShowsLargeContentViewer", 0),
        ],
    );
    props::copies(
        nsobject,
        &[
            "accessibilityLabel",
            "accessibilityHint",
            "accessibilityValue",
            "accessibilityIdentifier",
            "accessibilityLanguage",
        ],
    );
    props::objects(
        nsobject,
        &[
            "accessibilityElements",
            "accessibilityCustomActions",
            "accessibilityAttributedLabel",
            "accessibilityAttributedHint",
            "accessibilityAttributedValue",
            "accessibilityUserInputLabels",
            "accessibilityCustomRotors",
        ],
    );
    crate::objc::add_method(nsobject, "setIsAccessibilityElement:", |m| {
        props::set_raw(
            m.x(0),
            "isAccessibilityElement",
            crate::uikit::bool_arg(m, 2) as u64,
        );
        Ok(())
    });
}

/// `UIAccessibilityCustomAction`: a named action, with a target and
/// selector or a handler block, that assistive technology offers on an
/// element. Nothing performs them yet, but apps make them as they
/// configure cells.
pub(crate) fn setup_custom_action() {
    use crate::foundation::props;
    use crate::objc::{self, add_method as im};
    let nsobject = crate::foundation::nsobject();
    let cls = objc::class_named("UIAccessibilityCustomAction")
        .unwrap_or_else(|| objc::define_class("UIAccessibilityCustomAction", Some(nsobject), true));
    props::copies(cls, &["name", "actionHandler"]);
    props::objects(cls, &["attributedName", "image", "category"]);
    // The target is weak, like UIKit's.
    props::scalars(cls, &[("target", 0), ("selector", 0)]);
    /// Sets up a new action from its name (plain or attributed), image,
    /// target and selector, or handler.
    fn init(
        m: &mut dyn Machine,
        name: u64,
        attributed: bool,
        image: u64,
        target: u64,
        selector: u64,
        handler: u64,
    ) -> Result<()> {
        let obj = m.x(0);
        let obj = objc::send(m, obj, "init", &[])?;
        if attributed {
            props::set_object(m, obj, "attributedName", name)?;
            let plain = objc::send(m, name, "string", &[])?;
            let copy = objc::send(m, plain, "copy", &[])?;
            props::set_object(m, obj, "name", copy)?;
            objc::release(m, copy)?;
        } else if name != 0 {
            let copy = objc::send(m, name, "copy", &[])?;
            props::set_object(m, obj, "name", copy)?;
            objc::release(m, copy)?;
        }
        props::set_object(m, obj, "image", image)?;
        props::set_raw(obj, "target", target);
        props::set_raw(obj, "selector", selector);
        if handler != 0 {
            let copy = objc::send(m, handler, "copy", &[])?;
            props::set_object(m, obj, "actionHandler", copy)?;
            objc::release(m, copy)?;
        }
        ret(m, obj)
    }
    for (sel, f) in [
        (
            "initWithName:target:selector:",
            (|m: &mut dyn Machine| {
                let (n, t, s) = (m.x(2), m.x(3), m.x(4));
                init(m, n, false, 0, t, s, 0)
            }) as HostFn,
        ),
        ("initWithAttributedName:target:selector:", |m| {
            let (n, t, s) = (m.x(2), m.x(3), m.x(4));
            init(m, n, true, 0, t, s, 0)
        }),
        ("initWithName:image:target:selector:", |m| {
            let (n, i, t, s) = (m.x(2), m.x(3), m.x(4), m.x(5));
            init(m, n, false, i, t, s, 0)
        }),
        ("initWithName:actionHandler:", |m| {
            let (n, h) = (m.x(2), m.x(3));
            init(m, n, false, 0, 0, 0, h)
        }),
        ("initWithAttributedName:actionHandler:", |m| {
            let (n, h) = (m.x(2), m.x(3));
            init(m, n, true, 0, 0, 0, h)
        }),
        ("initWithName:image:actionHandler:", |m| {
            let (n, i, h) = (m.x(2), m.x(3), m.x(4));
            init(m, n, false, i, 0, 0, h)
        }),
        ("initWithAttributedName:image:actionHandler:", |m| {
            let (n, i, h) = (m.x(2), m.x(3), m.x(4));
            init(m, n, true, i, 0, 0, h)
        }),
    ] {
        im(cls, sel, f);
    }
}
