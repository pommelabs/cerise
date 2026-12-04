//! Framework classes that are declared with their place in the class
//! hierarchy but have no methods of their own yet.
//!
//! An app's classes name their superclasses, and its code names classes it
//! uses, so a missing class stops the app before it runs. Declaring these
//! lets it load; a message the runtime doesn't implement then raises
//! `unrecognized selector` as usual, which reports the exact gap. A class
//! implemented elsewhere is skipped here, so entries can stay until they
//! are cleaned up.
//!
//! Each entry is `(class, superclass)`, superclasses first.

const CLASSES: &[(&str, &str)] = &[
    // Foundation
    ("NSAttributedString", "NSObject"),
    ("NSMutableAttributedString", "NSAttributedString"),
    ("NSOperation", "NSObject"),
    ("NSBlockOperation", "NSOperation"),
    ("NSOperationQueue", "NSObject"),
    ("NSCache", "NSObject"),
    ("NSCalendar", "NSObject"),
    ("NSCharacterSet", "NSObject"),
    ("NSMutableCharacterSet", "NSCharacterSet"),
    ("NSData", "NSObject"),
    ("NSMutableData", "NSData"),
    ("NSFormatter", "NSObject"),
    ("NSDateFormatter", "NSFormatter"),
    ("NSNumberFormatter", "NSFormatter"),
    ("NSMeasurementFormatter", "NSFormatter"),
    ("NSRelativeDateTimeFormatter", "NSFormatter"),
    ("NSError", "NSObject"),
    ("NSFileManager", "NSObject"),
    ("NSHTTPCookie", "NSObject"),
    ("NSHTTPCookieStorage", "NSObject"),
    ("NSURLResponse", "NSObject"),
    ("NSHTTPURLResponse", "NSURLResponse"),
    ("NSHashTable", "NSObject"),
    ("NSMapTable", "NSObject"),
    ("NSLocale", "NSObject"),
    ("NSLock", "NSObject"),
    ("NSRecursiveLock", "NSObject"),
    ("NSCondition", "NSObject"),
    ("NSMeasurement", "NSObject"),
    ("NSIndexSet", "NSObject"),
    ("NSMutableIndexSet", "NSIndexSet"),
    ("NSOrderedSet", "NSObject"),
    ("NSMutableOrderedSet", "NSOrderedSet"),
    ("NSURLRequest", "NSObject"),
    ("NSMutableURLRequest", "NSURLRequest"),
    ("NSNotification", "NSObject"),
    ("NSNotificationCenter", "NSObject"),
    ("NSProcessInfo", "NSObject"),
    ("NSRegularExpression", "NSObject"),
    ("NSScanner", "NSObject"),
    ("NSTimeZone", "NSObject"),
    ("NSURLCache", "NSObject"),
    ("NSURLComponents", "NSObject"),
    ("NSURLProtocol", "NSObject"),
    ("NSURLQueryItem", "NSObject"),
    ("NSURLSession", "NSObject"),
    ("NSURLSessionConfiguration", "NSObject"),
    ("NSURLSessionTask", "NSObject"),
    ("NSURLSessionDataTask", "NSURLSessionTask"),
    ("NSUUID", "NSObject"),
    ("NSUserDefaults", "NSObject"),
    ("NSUnit", "NSObject"),
    ("NSDimension", "NSUnit"),
    ("NSUnitAngle", "NSDimension"),
    ("NSUnitArea", "NSDimension"),
    ("NSUnitConcentrationMass", "NSDimension"),
    ("NSUnitDuration", "NSDimension"),
    ("NSUnitFuelEfficiency", "NSDimension"),
    ("NSUnitInformationStorage", "NSDimension"),
    ("NSUnitLength", "NSDimension"),
    ("NSUnitMass", "NSDimension"),
    ("NSUnitSpeed", "NSDimension"),
    ("NSUnitTemperature", "NSDimension"),
    ("NSUnitVolume", "NSDimension"),
    ("NSFileHandle", "NSObject"),
    ("NSISO8601DateFormatter", "NSFormatter"),
    ("NSStream", "NSObject"),
    ("NSInputStream", "NSStream"),
    ("NSOutputStream", "NSStream"),
    ("NSPointerArray", "NSObject"),
    ("NSSortDescriptor", "NSObject"),
    ("NSURLAuthenticationChallenge", "NSObject"),
    ("NSUserActivity", "NSObject"),
    // UIKit's text classes
    ("NSParagraphStyle", "NSObject"),
    ("NSMutableParagraphStyle", "NSParagraphStyle"),
    ("NSShadow", "NSObject"),
    ("NSTextAttachment", "NSObject"),
    ("NSTextContainer", "NSObject"),
    ("NSLayoutManager", "NSObject"),
    ("NSTextStorage", "NSMutableAttributedString"),
    ("NSLayoutConstraint", "NSObject"),
    // UniformTypeIdentifiers
    ("UTType", "NSObject"),
    // AVFoundation
    ("AVAsset", "NSObject"),
    ("AVURLAsset", "AVAsset"),
    // AVFAudio
    ("AVAudioSessionPortDescription", "NSObject"),
    ("AVAudioSessionRouteDescription", "NSObject"),
    // Photos
    ("PHObject", "NSObject"),
    ("PHAsset", "PHObject"),
    ("PHObjectPlaceholder", "PHObject"),
    ("PHChangeRequest", "NSObject"),
    ("PHAssetChangeRequest", "PHChangeRequest"),
    ("PHAssetResource", "NSObject"),
    ("PHAssetResourceManager", "NSObject"),
    ("PHAssetResourceRequestOptions", "NSObject"),
    ("PHImageManager", "NSObject"),
    ("PHPhotoLibrary", "NSObject"),
    // UserNotifications
    ("UNUserNotificationCenter", "NSObject"),
    // WebKit
    ("WKUserContentController", "NSObject"),
    ("WKUserScript", "NSObject"),
    ("WKWebView", "UIView"),
    ("WKWebViewConfiguration", "NSObject"),
    // QuickLook
    ("QLPreviewController", "UIViewController"),
    // QuartzCore
    ("CALayer", "NSObject"),
    ("CAGradientLayer", "CALayer"),
    ("CAReplicatorLayer", "CALayer"),
    ("CAShapeLayer", "CALayer"),
    ("CADisplayLink", "NSObject"),
    // UIKit
    ("UIImageAsset", "NSObject"),
    ("UIControl", "UIView"),
    ("UIButton", "UIControl"),
    ("UISwitch", "UIControl"),
    ("UITextField", "UIControl"),
    ("UIRefreshControl", "UIControl"),
    ("UIActivityIndicatorView", "UIView"),
    ("UIScrollView", "UIView"),
    ("UITableView", "UIScrollView"),
    ("UITextView", "UIScrollView"),
    ("UIStackView", "UIView"),
    ("UITableViewCell", "UIView"),
    ("UIToolbar", "UIView"),
    ("UIActivityViewController", "UIViewController"),
    ("UIAlertController", "UIViewController"),
    ("UIDocumentPickerViewController", "UIViewController"),
    ("UINavigationController", "UIViewController"),
    ("UITabBarController", "UIViewController"),
    ("UIAlertAction", "NSObject"),
    ("UIBarItem", "NSObject"),
    ("UIBarButtonItem", "UIBarItem"),
    ("UIBezierPath", "NSObject"),
    ("UIDevice", "NSObject"),
    ("UIFontMetrics", "NSObject"),
    ("UIGestureRecognizer", "NSObject"),
    ("UITapGestureRecognizer", "UIGestureRecognizer"),
    ("UILongPressGestureRecognizer", "UIGestureRecognizer"),
    ("UIHoverGestureRecognizer", "UIGestureRecognizer"),
    ("UIPanGestureRecognizer", "UIGestureRecognizer"),
    ("UIPinchGestureRecognizer", "UIGestureRecognizer"),
    ("UIGraphicsRenderer", "NSObject"),
    ("UIGraphicsImageRenderer", "UIGraphicsRenderer"),
    ("UIGraphicsRendererFormat", "NSObject"),
    ("UIGraphicsImageRendererFormat", "UIGraphicsRendererFormat"),
    ("UIMenuElement", "NSObject"),
    ("UICommand", "UIMenuElement"),
    ("UIKeyCommand", "UICommand"),
    ("UILargeContentViewerInteraction", "NSObject"),
    ("UIMenuController", "NSObject"),
    ("UIOpenURLContext", "NSObject"),
    ("UIPasteboard", "NSObject"),
    ("UIDropProposal", "NSObject"),
    ("UITextDropProposal", "UIDropProposal"),
    ("UITextInputPasswordRules", "NSObject"),
    ("UITraitCollection", "NSObject"),
    ("UIViewLayoutRegion", "NSObject"),
    ("UIAccessibilityCustomAction", "NSObject"),
    ("UIAccessibilityElement", "NSObject"),
];

pub(crate) fn setup() {
    for &(name, sup) in CLASSES {
        if crate::objc::class_named(name).is_some() {
            continue;
        }
        let sup = crate::objc::class_named(sup)
            .unwrap_or_else(|| panic!("{name}'s superclass {sup} is not defined"));
        crate::objc::define_class(name, Some(sup), true);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn superclasses_come_first() {
        let mut seen = std::collections::HashSet::new();
        for &(name, sup) in super::CLASSES {
            assert!(
                seen.contains(sup) || !super::CLASSES.iter().any(|&(n, _)| n == sup),
                "{name} comes before {sup}"
            );
            assert!(seen.insert(name), "{name} is listed twice");
        }
    }
}
