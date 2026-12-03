/* cerise: WKScriptMessage, a message a page posts to a handler. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
@class WKFrameInfo, WKWebView;
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKScriptMessage : NSObject
@property (nonatomic, readonly, copy) id body;
@property (nullable, nonatomic, readonly, weak) WKWebView *webView;
@property (nonatomic, readonly, copy) WKFrameInfo *frameInfo;
@property (nonatomic, readonly, copy) NSString *name;
@end
NS_ASSUME_NONNULL_END
