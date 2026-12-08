/* cerise: AVAsset and AVURLAsset. A subset: creating an asset for a URL and
   reading its URL and duration. */
#import <Foundation/Foundation.h>
#import <CoreMedia/CMTime.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface AVAsset : NSObject <NSCopying>
+ (instancetype)assetWithURL:(NSURL *)URL;
@property (nonatomic, readonly) CMTime duration;
@end

FOUNDATION_EXPORT NSString *const AVURLAssetPreferPreciseDurationAndTimingKey API_AVAILABLE(ios(4.0));

API_AVAILABLE(ios(4.0))
@interface AVURLAsset : AVAsset
+ (instancetype)URLAssetWithURL:(NSURL *)URL options:(nullable NSDictionary<NSString *, id> *)options;
- (instancetype)initWithURL:(NSURL *)URL options:(nullable NSDictionary<NSString *, id> *)options NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly, copy) NSURL *URL;
@end
NS_ASSUME_NONNULL_END
