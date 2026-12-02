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
