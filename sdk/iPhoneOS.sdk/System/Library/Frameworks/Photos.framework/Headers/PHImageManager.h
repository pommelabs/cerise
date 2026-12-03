/* cerise: PHImageManager, which loads images and video for assets. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
NS_ASSUME_NONNULL_BEGIN

typedef int32_t PHImageRequestID;
static const PHImageRequestID PHInvalidImageRequestID = 0;

API_AVAILABLE(ios(8))
@interface PHImageManager : NSObject
+ (PHImageManager *)defaultManager;
- (void)cancelImageRequest:(PHImageRequestID)requestID;
@end

API_AVAILABLE(ios(8))
@interface PHCachingImageManager : PHImageManager
@end

NS_ASSUME_NONNULL_END
