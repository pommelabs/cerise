/* cerise: PHImageManager, which loads images and video for assets. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <ImageIO/ImageIO.h>
#import <UIKit/UIImage.h>
/* Photos' video requests hand back AVFoundation objects, so importing Photos
   makes AVFoundation visible, as on iOS (camera permission checks next to
   photo library ones rely on it). */
#import <AVFoundation/AVFoundation.h>
@class PHAsset;
NS_ASSUME_NONNULL_BEGIN

typedef int32_t PHImageRequestID;
static const PHImageRequestID PHInvalidImageRequestID = 0;

/* Raw values follow .NET for iOS's MIT-licensed Photos bindings
   (dotnet/macios, src/Photos/Enums.cs). */
typedef NS_ENUM(NSInteger, PHImageContentMode) {
  PHImageContentModeAspectFit = 0,
  PHImageContentModeAspectFill = 1,
  PHImageContentModeDefault = PHImageContentModeAspectFit,
} API_AVAILABLE(ios(8));

typedef NS_ENUM(NSInteger, PHImageRequestOptionsVersion) {
  PHImageRequestOptionsVersionCurrent = 0,
  PHImageRequestOptionsVersionUnadjusted = 1,
  PHImageRequestOptionsVersionOriginal = 2,
} API_AVAILABLE(ios(8));

typedef NS_ENUM(NSInteger, PHImageRequestOptionsDeliveryMode) {
  PHImageRequestOptionsDeliveryModeOpportunistic = 0,
  PHImageRequestOptionsDeliveryModeHighQualityFormat = 1,
  PHImageRequestOptionsDeliveryModeFastFormat = 2,
} API_AVAILABLE(ios(8));

typedef NS_ENUM(NSInteger, PHImageRequestOptionsResizeMode) {
  PHImageRequestOptionsResizeModeNone = 0,
  PHImageRequestOptionsResizeModeFast = 1,
  PHImageRequestOptionsResizeModeExact = 2,
} API_AVAILABLE(ios(8));

typedef void (^PHAssetImageProgressHandler)(double progress, NSError *_Nullable error, BOOL *stop, NSDictionary *_Nullable info) API_AVAILABLE(ios(8));

/* The largest size an image request can ask for: the asset's full size. */
extern const CGSize PHImageManagerMaximumSize API_AVAILABLE(ios(8));

/* Keys in the info dictionary a result handler gets. */
extern NSString *const PHImageResultIsInCloudKey API_AVAILABLE(ios(8));
extern NSString *const PHImageResultIsDegradedKey API_AVAILABLE(ios(8));
extern NSString *const PHImageResultRequestIDKey API_AVAILABLE(ios(8));
extern NSString *const PHImageCancelledKey API_AVAILABLE(ios(8));
extern NSString *const PHImageErrorKey API_AVAILABLE(ios(8));

API_AVAILABLE(ios(8))
@interface PHImageRequestOptions : NSObject <NSCopying>
@property (nonatomic, assign, getter=isNetworkAccessAllowed) BOOL networkAccessAllowed;
@property (nonatomic, assign, getter=isSynchronous) BOOL synchronous;
@property (nonatomic, assign) PHImageRequestOptionsVersion version;
@property (nonatomic, assign) PHImageRequestOptionsDeliveryMode deliveryMode;
@property (nonatomic, assign) PHImageRequestOptionsResizeMode resizeMode;
@property (nonatomic, assign) CGRect normalizedCropRect;
@property (nonatomic, copy, nullable) PHAssetImageProgressHandler progressHandler;
@end

API_AVAILABLE(ios(8))
@interface PHVideoRequestOptions : NSObject
@property (nonatomic, assign, getter=isNetworkAccessAllowed) BOOL networkAccessAllowed;
@end

API_AVAILABLE(ios(8))
@interface PHImageManager : NSObject
+ (PHImageManager *)defaultManager;
- (void)cancelImageRequest:(PHImageRequestID)requestID;
- (PHImageRequestID)requestImageForAsset:(PHAsset *)asset targetSize:(CGSize)targetSize contentMode:(PHImageContentMode)contentMode options:(nullable PHImageRequestOptions *)options resultHandler:(void (^)(UIImage *_Nullable result, NSDictionary *_Nullable info))resultHandler;
- (PHImageRequestID)requestImageDataForAsset:(PHAsset *)asset options:(nullable PHImageRequestOptions *)options resultHandler:(void (^)(NSData *_Nullable imageData, NSString *_Nullable dataUTI, UIImageOrientation orientation, NSDictionary *_Nullable info))resultHandler API_DEPRECATED_WITH_REPLACEMENT("-requestImageDataAndOrientationForAsset:options:resultHandler:", ios(8, 13));
- (PHImageRequestID)requestImageDataAndOrientationForAsset:(PHAsset *)asset options:(nullable PHImageRequestOptions *)options resultHandler:(void (^)(NSData *_Nullable imageData, NSString *_Nullable dataUTI, CGImagePropertyOrientation orientation, NSDictionary *_Nullable info))resultHandler API_AVAILABLE(ios(13));
- (PHImageRequestID)requestAVAssetForVideo:(PHAsset *)asset options:(nullable PHVideoRequestOptions *)options resultHandler:(void (^)(AVAsset *_Nullable asset, AVAudioMix *_Nullable audioMix, NSDictionary *_Nullable info))resultHandler;
@end

API_AVAILABLE(ios(8))
@interface PHCachingImageManager : PHImageManager
@end

NS_ASSUME_NONNULL_END
