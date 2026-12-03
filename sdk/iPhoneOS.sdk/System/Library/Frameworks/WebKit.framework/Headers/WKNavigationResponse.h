/* cerise: WKNavigationResponse, the response a navigation delegate can
   allow or cancel before it is displayed. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKNavigationResponse : NSObject
@property (nonatomic, readonly, getter=isForMainFrame) BOOL forMainFrame;
@property (nonatomic, readonly, copy) NSURLResponse *response;
@property (nonatomic, readonly) BOOL canShowMIMEType;
@end
NS_ASSUME_NONNULL_END
