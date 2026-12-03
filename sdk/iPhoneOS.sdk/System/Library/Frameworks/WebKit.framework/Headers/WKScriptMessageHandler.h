/* cerise: WKScriptMessageHandler. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
@class WKScriptMessage, WKUserContentController;
WK_SWIFT_UI_ACTOR
@protocol WKScriptMessageHandler <NSObject>
@required
- (void)userContentController:(WKUserContentController *)userContentController didReceiveScriptMessage:(WKScriptMessage *)message;
@end
NS_ASSUME_NONNULL_END
