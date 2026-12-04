/* cerise: WKFrameInfo, a frame of a web page. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
@class WKSecurityOrigin, WKWebView;
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKFrameInfo : NSObject <NSCopying>
@property (nonatomic, readonly, getter=isMainFrame) BOOL mainFrame;
@property (nonatomic, readonly, copy) NSURLRequest *request;
@property (nonatomic, readonly, weak, nullable) WKWebView *webView API_AVAILABLE(ios(11.0));
@property (nonatomic, readonly) WKSecurityOrigin *securityOrigin API_AVAILABLE(ios(9.0));
@end
NS_ASSUME_NONNULL_END
