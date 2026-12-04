/* cerise: WKContextMenuElementInfo, the element a context menu is for. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.0))
@interface WKContextMenuElementInfo : NSObject
@property (nonatomic, readonly, nullable) NSURL *linkURL;
@end
NS_ASSUME_NONNULL_END
