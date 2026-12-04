//! Framework data symbols that are plain values: notification names,
//! dictionary keys, attribute names, enumeration-like strings, and numeric
//! constants such as font weights and accessibility traits.
//!
//! An `extern NSString *const` is a variable holding a string object, so
//! each string symbol is an 8-byte cell pointing at a constant string. Most
//! strings hold their own name (as the frameworks' notification names and
//! keys do); the ones apps see a different value for are listed with it.

use crate::foundation;
use crate::mem;

/// String constants whose value is their name without the leading `_`.
const NAMED: &[&str] = &[
    // IOSurface: surface property keys.
    "_kIOSurfaceAllocSize",
    "_kIOSurfaceBytesPerElement",
    "_kIOSurfaceBytesPerRow",
    "_kIOSurfaceColorSpace",
    "_kIOSurfaceHeight",
    "_kIOSurfacePixelFormat",
    "_kIOSurfaceWidth",
    // Core Graphics: colour space names.
    "_kCGColorSpaceSRGB",
    "_kCGColorSpaceExtendedSRGB",
    // UIKit: application and scene life cycle.
    "_UIApplicationDidBecomeActiveNotification",
    "_UIApplicationDidChangeStatusBarFrameNotification",
    "_UIApplicationDidEnterBackgroundNotification",
    "_UIApplicationDidFinishLaunchingNotification",
    "_UIApplicationDidReceiveMemoryWarningNotification",
    "_UIApplicationWillChangeStatusBarFrameNotification",
    "_UIApplicationWillEnterForegroundNotification",
    "_UIApplicationWillResignActiveNotification",
    "_UIApplicationWillTerminateNotification",
    "_UIApplicationLaunchOptionsURLKey",
    "_UIApplicationLaunchOptionsUserActivityDictionaryKey",
    "_UIApplicationLaunchOptionsUserActivityTypeKey",
    "_UIApplicationStatusBarFrameUserInfoKey",
    "_UIWindowDidBecomeVisibleNotification",
    "_UIDeviceOrientationDidChangeNotification",
    "_UIDeviceProximityStateDidChangeNotification",
    "_UIContentSizeCategoryDidChangeNotification",
    "_UIContentSizeCategoryNewValueKey",
    // UIKit: keyboard.
    "_UIKeyboardAnimationCurveUserInfoKey",
    "_UIKeyboardAnimationDurationUserInfoKey",
    "_UIKeyboardDidChangeFrameNotification",
    "_UIKeyboardDidHideNotification",
    "_UIKeyboardDidShowNotification",
    "_UIKeyboardFrameBeginUserInfoKey",
    "_UIKeyboardFrameEndUserInfoKey",
    "_UIKeyboardIsLocalUserInfoKey",
    "_UIKeyboardWillChangeFrameNotification",
    "_UIKeyboardWillHideNotification",
    "_UIKeyboardWillShowNotification",
    "_UITextFieldTextDidChangeNotification",
    "_UITextViewTextDidChangeNotification",
    // UIKit: accessibility.
    "_UIAccessibilityAnnouncementDidFinishNotification",
    "_UIAccessibilityAnnouncementKeyStringValue",
    "_UIAccessibilityAnnouncementKeyWasSuccessful",
    "_UIAccessibilityBoldTextStatusDidChangeNotification",
    "_UIAccessibilityDarkerSystemColorsStatusDidChangeNotification",
    "_UIAccessibilityGrayscaleStatusDidChangeNotification",
    "_UIAccessibilityInvertColorsStatusDidChangeNotification",
    "_UIAccessibilityReduceMotionStatusDidChangeNotification",
    "_UIAccessibilityReduceTransparencyStatusDidChangeNotification",
    "_UIAccessibilityVoiceOverStatusDidChangeNotification",
    "_UIAccessibilitySpeechAttributeQueueAnnouncement",
    // UIKit: fonts.
    "_UIFontDescriptorFeatureSettingsAttribute",
    "_UIFontDescriptorTraitsAttribute",
    "_UIFontFeatureSelectorIdentifierKey",
    "_UIFontFeatureTypeIdentifierKey",
    "_UIFontSymbolicTrait",
    "_UIFontWeightTrait",
    // Foundation.
    "_NSFileSize",
    "_NSStringEncodingDetectionSuggestedEncodingsKey",
    "_NSUserActivityTypeBrowsingWeb",
    "_NSUserDefaultsDidChangeNotification",
    "_NSStreamNetworkServiceType",
    "_NSStreamSOCKSProxyConfigurationKey",
    "_NSStreamSOCKSProxyHostKey",
    "_NSStreamSOCKSProxyPasswordKey",
    "_NSStreamSOCKSProxyPortKey",
    "_NSStreamSOCKSProxyUserKey",
    "_NSDocumentTypeDocumentAttribute",
    // CoreFoundation and CFNetwork.
    "_kCFStreamPropertySocketSecurityLevel",
    "_kCFStreamPropertySSLPeerTrust",
    "_kCFStreamPropertySSLSettings",
    "_kCFStreamSSLValidatesCertificateChain",
    "_kCFProxyAutoConfigurationJavaScriptKey",
    "_kCFProxyAutoConfigurationURLKey",
    "_kCFProxyHostNameKey",
    "_kCFProxyPasswordKey",
    "_kCFProxyPortNumberKey",
    "_kCFProxyTypeAutoConfigurationJavaScript",
    "_kCFProxyTypeAutoConfigurationURL",
    "_kCFProxyTypeHTTP",
    "_kCFProxyTypeHTTPS",
    "_kCFProxyTypeKey",
    "_kCFProxyTypeSOCKS",
    "_kCFProxyUsernameKey",
    // CoreText.
    "_kCTFontManagerRegisteredFontsChangedNotification",
    "_AXPrefersNonBlinkingTextInsertionIndicatorDidChangeNotification",
    "_kCTFontVariationAttribute",
    "_kCTFontDisplayNameAttribute",
    "_kCTFontFamilyNameAttribute",
    "_kCTFontFamilyNameKey",
    "_kCTFontFormatAttribute",
    "_kCTFontFullNameKey",
    "_kCTFontNameAttribute",
    "_kCTFontPostScriptNameKey",
    "_kCTFontSizeAttribute",
    "_kCTFontSlantTrait",
    "_kCTFontStyleNameAttribute",
    "_kCTFontStyleNameKey",
    "_kCTFontSubFamilyNameKey",
    "_kCTFontSymbolicTrait",
    "_kCTFontTraitsAttribute",
    "_kCTFontVariationAxesAttribute",
    "_kCTFontVariationAxisDefaultValueKey",
    "_kCTFontVariationAxisIdentifierKey",
    "_kCTFontVariationAxisMaximumValueKey",
    "_kCTFontVariationAxisMinimumValueKey",
    "_kCTFontVariationAxisNameKey",
    "_kCTFontWeightTrait",
    "_kCTFontWidthTrait",
    "_kCGImagePropertyHasAlpha",
    "_kCGImagePropertyOrientation",
    "_kCGImagePropertyPixelHeight",
    "_kCGImagePropertyPixelWidth",
    "_kCGImagePropertyGIFDictionary",
    "_kCGImagePropertyGIFDelayTime",
    "_kCGImagePropertyGIFLoopCount",
    "_kCGImagePropertyGIFUnclampedDelayTime",
    "_kCGImageSourceCreateThumbnailFromImageAlways",
    "_kCGImageSourceCreateThumbnailFromImageIfAbsent",
    "_kCGImageSourceCreateThumbnailWithTransform",
    "_kCGImageSourceShouldAllowFloat",
    "_kCGImageSourceShouldCache",
    "_kCGImageSourceShouldCacheImmediately",
    "_kCGImageSourceThumbnailMaxPixelSize",
    "_kCGImageSourceTypeIdentifierHint",
    "_kCGImageDestinationLossyCompressionQuality",
    // Flutter's engine.
    "_NSCurrentLocaleDidChangeNotification",
    "_NSProcessInfoPowerStateDidChangeNotification",
    "_NSProcessInfoThermalStateDidChangeNotification",
    "_NSURLContentModificationDateKey",
    "_NSURLIsExcludedFromBackupKey",
    "_UIAccessibilityOnOffSwitchLabelsDidChangeNotification",
    "_UIAccessibilitySpeakScreenStatusDidChangeNotification",
    "_UIAccessibilitySpeechAttributeLanguage",
    "_UIAccessibilitySpeechAttributeSpellOut",
    "_UIAccessibilitySwitchControlStatusDidChangeNotification",
    "_UIAccessibilityVideoAutoplayStatusDidChangeNotification",
    "_UIApplicationLaunchOptionsShortcutItemKey",
    "_UIApplicationLaunchOptionsSourceApplicationKey",
    "_UIApplicationOpenURLOptionsAnnotationKey",
    "_UIApplicationOpenURLOptionsEventAttributionKey",
    "_UIApplicationOpenURLOptionsOpenInPlaceKey",
    "_UIApplicationOpenURLOptionsSourceApplicationKey",
    "_UISceneDidActivateNotification",
    "_UISceneDidDisconnectNotification",
    "_UISceneDidEnterBackgroundNotification",
    "_UISceneWillConnectNotification",
    "_UISceneWillDeactivateNotification",
    "_UISceneWillEnterForegroundNotification",
    "_UIScreenModeDidChangeNotification",
    "_MTLCommandBufferEncoderInfoErrorKey",
];

/// String constants with a value other than their name.
const VALUED: &[(&str, &str)] = &[
    // NSLocale components (the CFLocale keys they bridge to).
    ("_NSLocaleCountryCode", "kCFLocaleCountryCodeKey"),
    ("_NSLocaleLanguageCode", "kCFLocaleLanguageCodeKey"),
    ("_NSLocaleScriptCode", "kCFLocaleScriptCodeKey"),
    ("_NSLocaleVariantCode", "kCFLocaleVariantCodeKey"),
    // Attributed string keys.
    ("_NSAttachmentAttributeName", "NSAttachment"),
    ("_NSBackgroundColorAttributeName", "NSBackgroundColor"),
    ("_NSBaselineOffsetAttributeName", "NSBaselineOffset"),
    ("_NSFontAttributeName", "NSFont"),
    ("_NSForegroundColorAttributeName", "NSColor"),
    ("_NSKernAttributeName", "NSKern"),
    ("_NSParagraphStyleAttributeName", "NSParagraphStyle"),
    ("_NSShadowAttributeName", "NSShadow"),
    ("_NSStrikethroughColorAttributeName", "NSStrikethroughColor"),
    ("_NSStrikethroughStyleAttributeName", "NSStrikethrough"),
    ("_NSUnderlineColorAttributeName", "NSUnderlineColor"),
    ("_NSUnderlineStyleAttributeName", "NSUnderline"),
    ("_NSRTFDTextDocumentType", "NSRTFD"),
    // Stream service types.
    ("_NSStreamNetworkServiceTypeBackground", "background"),
    ("_NSStreamNetworkServiceTypeCallSignaling", "callsignaling"),
    ("_NSStreamNetworkServiceTypeVideo", "video"),
    ("_NSStreamNetworkServiceTypeVoIP", "voip"),
    ("_NSStreamNetworkServiceTypeVoice", "voice"),
    // Dynamic Type sizes.
    (
        "_UIContentSizeCategoryExtraSmall",
        "UICTContentSizeCategoryXS",
    ),
    ("_UIContentSizeCategorySmall", "UICTContentSizeCategoryS"),
    ("_UIContentSizeCategoryMedium", "UICTContentSizeCategoryM"),
    ("_UIContentSizeCategoryLarge", "UICTContentSizeCategoryL"),
    (
        "_UIContentSizeCategoryExtraLarge",
        "UICTContentSizeCategoryXL",
    ),
    (
        "_UIContentSizeCategoryExtraExtraLarge",
        "UICTContentSizeCategoryXXL",
    ),
    (
        "_UIContentSizeCategoryExtraExtraExtraLarge",
        "UICTContentSizeCategoryXXXL",
    ),
    (
        "_UIContentSizeCategoryAccessibilityMedium",
        "UICTContentSizeCategoryAccessibilityM",
    ),
    (
        "_UIContentSizeCategoryAccessibilityLarge",
        "UICTContentSizeCategoryAccessibilityL",
    ),
    (
        "_UIContentSizeCategoryAccessibilityExtraLarge",
        "UICTContentSizeCategoryAccessibilityXL",
    ),
    (
        "_UIContentSizeCategoryAccessibilityExtraExtraLarge",
        "UICTContentSizeCategoryAccessibilityXXL",
    ),
    (
        "_UIContentSizeCategoryAccessibilityExtraExtraExtraLarge",
        "UICTContentSizeCategoryAccessibilityXXXL",
    ),
    // Text styles.
    ("_UIFontTextStyleBody", "UICTFontTextStyleBody"),
    ("_UIFontTextStyleCallout", "UICTFontTextStyleCallout"),
    ("_UIFontTextStyleCaption1", "UICTFontTextStyleCaption1"),
    ("_UIFontTextStyleCaption2", "UICTFontTextStyleCaption2"),
    ("_UIFontTextStyleFootnote", "UICTFontTextStyleFootnote"),
    ("_UIFontTextStyleHeadline", "UICTFontTextStyleHeadline"),
    ("_UIFontTextStyleLargeTitle", "UICTFontTextStyleTitle0"),
    ("_UIFontTextStyleSubheadline", "UICTFontTextStyleSubhead"),
    ("_UIFontTextStyleTitle1", "UICTFontTextStyleTitle1"),
    ("_UIFontTextStyleTitle2", "UICTFontTextStyleTitle2"),
    ("_UIFontTextStyleTitle3", "UICTFontTextStyleTitle3"),
    (
        "_UIFontDescriptorSystemDesignDefault",
        "NSCTFontUIFontDesignDefault",
    ),
    (
        "_UIFontDescriptorSystemDesignMonospaced",
        "NSCTFontUIFontDesignMonospaced",
    ),
    (
        "_UIFontDescriptorSystemDesignRounded",
        "NSCTFontUIFontDesignRounded",
    ),
    (
        "_UIFontDescriptorSystemDesignSerif",
        "NSCTFontUIFontDesignSerif",
    ),
    // Text content types (autofill hints).
    ("_UITextContentTypeAddressCity", "address-level2"),
    ("_UITextContentTypeAddressCityAndState", "address-level1+2"),
    ("_UITextContentTypeAddressState", "address-level1"),
    ("_UITextContentTypeCountryName", "country-name"),
    ("_UITextContentTypeCreditCardNumber", "cc-number"),
    ("_UITextContentTypeDateTime", "date-time"),
    ("_UITextContentTypeEmailAddress", "email"),
    ("_UITextContentTypeFamilyName", "family-name"),
    ("_UITextContentTypeFlightNumber", "flight-number"),
    ("_UITextContentTypeFullStreetAddress", "street-address"),
    ("_UITextContentTypeGivenName", "given-name"),
    ("_UITextContentTypeJobTitle", "organization-title"),
    ("_UITextContentTypeLocation", "location"),
    ("_UITextContentTypeMiddleName", "additional-name"),
    ("_UITextContentTypeName", "name"),
    ("_UITextContentTypeNamePrefix", "honorific-prefix"),
    ("_UITextContentTypeNameSuffix", "honorific-suffix"),
    ("_UITextContentTypeNewPassword", "new-password"),
    ("_UITextContentTypeNickname", "nickname"),
    ("_UITextContentTypeOneTimeCode", "one-time-code"),
    ("_UITextContentTypeOrganizationName", "organization"),
    ("_UITextContentTypePassword", "password"),
    ("_UITextContentTypePostalCode", "postal-code"),
    (
        "_UITextContentTypeShipmentTrackingNumber",
        "shipment-tracking-number",
    ),
    ("_UITextContentTypeStreetAddressLine1", "address-line1"),
    ("_UITextContentTypeStreetAddressLine2", "address-line2"),
    ("_UITextContentTypeSublocality", "address-level3"),
    ("_UITextContentTypeTelephoneNumber", "tel"),
    ("_UITextContentTypeURL", "url"),
    ("_UITextContentTypeUsername", "username"),
    // Other UIKit strings.
    ("_UIKeyInputEscape", "\u{1b}"),
    ("_UIApplicationOpenSettingsURLString", "app-settings:"),
    // Core Animation.
    ("_kCACornerCurveCircular", "circular"),
    ("_kCACornerCurveContinuous", "continuous"),
    ("_kCAFillRuleEvenOdd", "even-odd"),
    ("_kCAFilterNearest", "nearest"),
    ("_kCAFilterTrilinear", "trilinear"),
    ("_kCAGradientLayerRadial", "radial"),
    // CoreFoundation, CFNetwork, CoreServices.
    ("_kCFBundleIdentifierKey", "CFBundleIdentifier"),
    ("_kCFBundleNameKey", "CFBundleName"),
    ("_kCFHTTPVersion1_1", "HTTP/1.1"),
    ("_kUTTagClassFilenameExtension", "public.filename-extension"),
    ("_kUTTagClassMIMEType", "public.mime-type"),
    ("_kUTTypeFlatRTFD", "com.apple.flat-rtfd"),
    ("_kUTTypeJPEG", "public.jpeg"),
    ("_kUTTypePNG", "public.png"),
    ("_kUTTypeUTF8PlainText", "public.utf8-plain-text"),
];

/// `CGFloat` and `NSTimeInterval` constants.
const DOUBLES: &[(&str, f64)] = &[
    ("_UIViewNoIntrinsicMetric", -1.0),
    ("_UIFontWeightUltraLight", -0.8),
    ("_UIFontWeightThin", -0.6),
    ("_UIFontWeightLight", -0.4),
    ("_UIFontWeightMedium", 0.23),
    ("_UIFontWeightSemibold", 0.3),
    ("_UIFontWeightHeavy", 0.56),
    ("_UIFontWeightBlack", 0.62),
    ("_UIWindowLevelStatusBar", 1000.0),
    ("_UIWindowLevelAlert", 2000.0),
    ("_UINavigationControllerHideShowBarDuration", 0.2),
];

/// `UIAccessibilityTraits` bits (and the `UIAccessibilityNotifications`
/// values, which are small integers).
const INTEGERS: &[(&str, u64)] = &[
    ("_UIAccessibilityTraitNone", 0),
    ("_UIAccessibilityTraitButton", 1 << 0),
    ("_UIAccessibilityTraitLink", 1 << 1),
    ("_UIAccessibilityTraitImage", 1 << 2),
    ("_UIAccessibilityTraitSelected", 1 << 3),
    ("_UIAccessibilityTraitPlaysSound", 1 << 4),
    ("_UIAccessibilityTraitKeyboardKey", 1 << 5),
    ("_UIAccessibilityTraitStaticText", 1 << 6),
    ("_UIAccessibilityTraitSummaryElement", 1 << 7),
    ("_UIAccessibilityTraitNotEnabled", 1 << 8),
    ("_UIAccessibilityTraitUpdatesFrequently", 1 << 9),
    ("_UIAccessibilityTraitSearchField", 1 << 10),
    ("_UIAccessibilityTraitStartsMediaSession", 1 << 11),
    ("_UIAccessibilityTraitAdjustable", 1 << 12),
    ("_UIAccessibilityTraitAllowsDirectInteraction", 1 << 13),
    ("_UIAccessibilityTraitCausesPageTurn", 1 << 14),
    ("_UIAccessibilityTraitHeader", 1 << 16),
    ("_UIAccessibilityTraitTabBar", 1 << 17),
    ("_UIAccessibilityScreenChangedNotification", 1000),
    ("_UIAccessibilityLayoutChangedNotification", 1001),
    ("_UIAccessibilityAnnouncementNotification", 1008),
    ("_UIAccessibilityPageScrolledNotification", 1009),
    ("_UIBackgroundTaskInvalid", 0),
    // Core Foundation: allocators are references to nothing (the default
    // allocator) and callback tables are only compared by address.
    ("_kCFAllocatorDefault", 0),
    ("_kCFAllocatorSystemDefault", 0),
    ("_kCFAllocatorMalloc", 0),
    ("_kCFAllocatorNull", 0),
    ("_kCFTypeArrayCallBacks", 0),
    ("_kCFTypeDictionaryKeyCallBacks", 0),
    ("_kCFTypeDictionaryValueCallBacks", 0),
    ("_kCFCopyStringDictionaryKeyCallBacks", 0),
    ("_kCFTypeSetCallBacks", 0),
];

fn cell(v: u64) -> u64 {
    let p = mem::leak(8);
    // SAFETY: a fresh 8-byte allocation.
    unsafe { mem::write(p, v) };
    p
}

/// The identity `CATransform3D`: sixteen `CGFloat`s.
fn identity_transform() -> u64 {
    let p = mem::leak(128);
    for i in 0..4 {
        // SAFETY: inside the 128-byte allocation.
        unsafe { mem::write(p + (i * 5 * 8) as u64, 1.0f64) };
    }
    p
}

pub(crate) fn data() -> Vec<(&'static str, u64)> {
    let mut v: Vec<(&'static str, u64)> = NAMED
        .iter()
        .map(|&s| (s, cell(foundation::static_string(&s[1..]))))
        .collect();
    v.extend(
        VALUED
            .iter()
            .map(|&(s, value)| (s, cell(foundation::static_string(value)))),
    );
    v.extend(DOUBLES.iter().map(|&(s, d)| (s, cell(d.to_bits()))));
    v.extend(INTEGERS.iter().map(|&(s, i)| (s, cell(i))));
    v.extend([
        ("_CATransform3DIdentity", identity_transform()),
        // The empty collections themselves (not variables pointing at them).
        ("___NSArray0__struct", foundation::empty_array()),
        ("___NSDictionary0__struct", foundation::empty_dictionary()),
        // `SecRandomRef kSecRandomDefault` is NULL.
        ("_kSecRandomDefault", cell(0)),
    ]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn symbols_are_unique() {
        let mut names: Vec<&str> = NAMED.to_vec();
        names.extend(VALUED.iter().map(|v| v.0));
        names.extend(DOUBLES.iter().map(|v| v.0));
        names.extend(INTEGERS.iter().map(|v| v.0));
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n);
    }
}
