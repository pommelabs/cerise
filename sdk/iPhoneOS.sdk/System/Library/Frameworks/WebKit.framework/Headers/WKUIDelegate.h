/* cerise: WKUIDelegate. A subset: closing, and JavaScript's alert, confirm
   and prompt panels. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
@class WKFrameInfo, WKWebView;
WK_SWIFT_UI_ACTOR
@protocol WKUIDelegate <NSObject>
@optional
- (void)webViewDidClose:(WKWebView *)webView API_AVAILABLE(ios(9.0));
- (void)webView:(WKWebView *)webView runJavaScriptAlertPanelWithMessage:(NSString *)message initiatedByFrame:(WKFrameInfo *)frame completionHandler:(void (^)(void))completionHandler;
- (void)webView:(WKWebView *)webView runJavaScriptConfirmPanelWithMessage:(NSString *)message initiatedByFrame:(WKFrameInfo *)frame completionHandler:(void (^)(BOOL result))completionHandler;
- (void)webView:(WKWebView *)webView runJavaScriptTextInputPanelWithPrompt:(NSString *)prompt defaultText:(nullable NSString *)defaultText initiatedByFrame:(WKFrameInfo *)frame completionHandler:(void (^)(NSString * _Nullable result))completionHandler;
@end
NS_ASSUME_NONNULL_END
