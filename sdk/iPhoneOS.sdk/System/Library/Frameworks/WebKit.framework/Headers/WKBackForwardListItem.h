/* cerise: WKBackForwardListItem, a page in a web view's history. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKBackForwardListItem : NSObject
@property (readonly, copy) NSURL *URL;
@property (nullable, readonly, copy) NSString *title;
@property (readonly, copy) NSURL *initialURL;
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
