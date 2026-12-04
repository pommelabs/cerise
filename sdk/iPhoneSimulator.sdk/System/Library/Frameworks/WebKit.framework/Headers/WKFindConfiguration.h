/* cerise: WKFindConfiguration and WKFindResult, a search of a page's
   text. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface WKFindConfiguration : NSObject <NSCopying>
@property (nonatomic) BOOL backwards;
@property (nonatomic) BOOL caseSensitive;
@property (nonatomic) BOOL wraps;
@end
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface WKFindResult : NSObject <NSCopying>
- (instancetype)init NS_UNAVAILABLE;
@property (nonatomic, readonly) BOOL matchFound;
@end
NS_ASSUME_NONNULL_END
