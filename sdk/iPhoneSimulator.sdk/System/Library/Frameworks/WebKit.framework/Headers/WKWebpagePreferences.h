/* cerise: WKWebpagePreferences, settings that apply to one navigation. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, WKContentMode) {
    WKContentModeRecommended,
    WKContentModeMobile,
    WKContentModeDesktop
} API_AVAILABLE(ios(13.0));
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface WKWebpagePreferences : NSObject
@property (nonatomic) WKContentMode preferredContentMode;
@property (nonatomic) BOOL allowsContentJavaScript API_AVAILABLE(ios(14.0));
@property (nonatomic, getter=isLockdownModeEnabled) BOOL lockdownModeEnabled API_AVAILABLE(ios(16.0));
@end
NS_ASSUME_NONNULL_END
