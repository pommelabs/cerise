/* cerise: WKScriptMessageHandler. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
@class WKScriptMessage, WKUserContentController;
WK_SWIFT_UI_ACTOR
@protocol WKScriptMessageHandler <NSObject>
@required
- (void)userContentController:(WKUserContentController *)userContentController didReceiveScriptMessage:(WKScriptMessage *)message;
@end
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@protocol WKScriptMessageHandlerWithReply <NSObject>
- (void)userContentController:(WKUserContentController *)userContentController didReceiveScriptMessage:(WKScriptMessage *)message replyHandler:(WK_SWIFT_UI_ACTOR void (^)(id _Nullable reply, NSString * _Nullable errorMessage))replyHandler;
@end
NS_ASSUME_NONNULL_END
