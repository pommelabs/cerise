/* cerise: AVAssetImageGenerator, which makes still images from an asset's
   video at given times. Written from Apple's AVFoundation documentation. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <CoreMedia/CMTime.h>
#import <AVFoundation/AVAsset.h>
NS_ASSUME_NONNULL_BEGIN
/* How a requested image came out. */
typedef NS_ENUM(NSInteger, AVAssetImageGeneratorResult) {
    AVAssetImageGeneratorSucceeded = 0,
    AVAssetImageGeneratorFailed = 1,
    AVAssetImageGeneratorCancelled = 2,
};
/* Called once per requested time, on a background queue. */
typedef void (^AVAssetImageGeneratorCompletionHandler)(CMTime requestedTime, CGImageRef _Nullable image,
    CMTime actualTime, AVAssetImageGeneratorResult result, NSError * _Nullable error);
typedef NSString * AVAssetImageGeneratorApertureMode NS_TYPED_ENUM;
FOUNDATION_EXPORT AVAssetImageGeneratorApertureMode const AVAssetImageGeneratorApertureModeCleanAperture API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVAssetImageGeneratorApertureMode const AVAssetImageGeneratorApertureModeProductionAperture API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVAssetImageGeneratorApertureMode const AVAssetImageGeneratorApertureModeEncodedPixels API_AVAILABLE(ios(4.0));
API_AVAILABLE(ios(4.0))
@interface AVAssetImageGenerator : NSObject
+ (instancetype)assetImageGeneratorWithAsset:(AVAsset *)asset;
- (instancetype)initWithAsset:(AVAsset *)asset NS_DESIGNATED_INITIALIZER;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, readonly) AVAsset *asset API_AVAILABLE(ios(6.0));
/* Whether images are rotated by the video track's preferred transform. */
@property (nonatomic) BOOL appliesPreferredTrackTransform;
/* The largest size an image may have; zero means the video's own size. */
@property (nonatomic) CGSize maximumSize;
@property (nonatomic, copy, nullable) AVAssetImageGeneratorApertureMode apertureMode;
/* How far from a requested time an image may be taken. */
@property (nonatomic) CMTime requestedTimeToleranceBefore API_AVAILABLE(ios(5.0));
@property (nonatomic) CMTime requestedTimeToleranceAfter API_AVAILABLE(ios(5.0));
/* Makes one image now. The caller releases the image. */
- (nullable CGImageRef)copyCGImageAtTime:(CMTime)requestedTime actualTime:(nullable CMTime *)actualTime error:(NSError * _Nullable * _Nullable)outError CF_RETURNS_RETAINED API_DEPRECATED("Use generateCGImageAsynchronouslyForTime:completionHandler:", ios(4.0, 16.0));
/* Makes an image for each time (NSValues holding CMTimes), in order. */
- (void)generateCGImagesAsynchronouslyForTimes:(NSArray<NSValue *> *)requestedTimes completionHandler:(AVAssetImageGeneratorCompletionHandler)handler;
/* Makes one image. */
- (void)generateCGImageAsynchronouslyForTime:(CMTime)requestedTime completionHandler:(void (^)(CGImageRef _Nullable image, CMTime actualTime, NSError * _Nullable error))handler API_AVAILABLE(ios(16.0));
/* Stops the images not yet made; their handlers report cancellation. */
- (void)cancelAllCGImageGeneration;
@end
NS_ASSUME_NONNULL_END
