/* cerise: WKPreferences. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKPreferences : NSObject <NSSecureCoding>
@property (nonatomic) CGFloat minimumFontSize;
@property (nonatomic) BOOL javaScriptCanOpenWindowsAutomatically;
@property (nonatomic, getter=isFraudulentWebsiteWarningEnabled) BOOL fraudulentWebsiteWarningEnabled API_AVAILABLE(ios(13.0));
@property (nonatomic) BOOL javaScriptEnabled API_DEPRECATED("Use WKWebpagePreferences.allowsContentJavaScript", ios(8.0, 14.0));
@property (nonatomic, getter=isTextInteractionEnabled) BOOL textInteractionEnabled API_AVAILABLE(ios(14.5));
@property (nonatomic, getter=isElementFullscreenEnabled) BOOL elementFullscreenEnabled API_AVAILABLE(ios(16.4));
@property (nonatomic, getter=isSiteSpecificQuirksModeEnabled) BOOL siteSpecificQuirksModeEnabled API_AVAILABLE(ios(15.4));
@property (nonatomic) BOOL shouldPrintBackgrounds API_AVAILABLE(ios(16.4));
@end
NS_ASSUME_NONNULL_END
