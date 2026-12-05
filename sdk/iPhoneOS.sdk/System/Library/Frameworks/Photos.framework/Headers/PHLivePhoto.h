/* cerise: PHLivePhoto, a still photo with the short video and sound around
   it. Written from Apple's Photos documentation. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <Photos/PHImageManager.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage;
typedef int32_t PHLivePhotoRequestID;
static const PHLivePhotoRequestID PHLivePhotoRequestIDInvalid = 0;
/* Keys of the info dictionary a live photo request's handler receives. */
extern NSString * const PHLivePhotoInfoErrorKey API_AVAILABLE(ios(9.1));
extern NSString * const PHLivePhotoInfoIsDegradedKey API_AVAILABLE(ios(9.1));
extern NSString * const PHLivePhotoInfoCancelledKey API_AVAILABLE(ios(9.1));
API_AVAILABLE(ios(9.1))
@interface PHLivePhoto : NSObject <NSSecureCoding, NSCopying>
/* The photo's size in pixels. */
@property (readonly, nonatomic) CGSize size;
/* Loads a live photo from its photo and video files. The handler may run
   more than once: first with a lower-quality version, then the full one. */
+ (PHLivePhotoRequestID)requestLivePhotoWithResourceFileURLs:(NSArray<NSURL *> *)fileURLs
                                            placeholderImage:(nullable UIImage *)image
                                                  targetSize:(CGSize)targetSize
                                                 contentMode:(PHImageContentMode)contentMode
                                               resultHandler:(void (^)(PHLivePhoto * _Nullable livePhoto, NSDictionary *info))resultHandler;
+ (void)cancelLivePhotoRequestWithRequestID:(PHLivePhotoRequestID)requestID;
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
