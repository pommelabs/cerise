/* cerise: WKURLSchemeHandler, an app object that loads the URLs of a
   custom scheme. */
#import <WebKit/WKFoundation.h>
#import <WebKit/WKURLSchemeTask.h>
NS_ASSUME_NONNULL_BEGIN
@class WKWebView;
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(11.0))
@protocol WKURLSchemeHandler <NSObject>
- (void)webView:(WKWebView *)webView startURLSchemeTask:(id <WKURLSchemeTask>)urlSchemeTask;
- (void)webView:(WKWebView *)webView stopURLSchemeTask:(id <WKURLSchemeTask>)urlSchemeTask;
@end
NS_ASSUME_NONNULL_END
