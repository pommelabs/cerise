/* cerise: WKSnapshotConfiguration, what part of a web view a snapshot
   takes. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(11.0))
@interface WKSnapshotConfiguration : NSObject <NSCopying>
@property (nonatomic) CGRect rect;
@property (nullable, nonatomic, copy) NSNumber *snapshotWidth;
@property (nonatomic) BOOL afterScreenUpdates API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
