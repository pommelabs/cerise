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
    ]);
    v
}
