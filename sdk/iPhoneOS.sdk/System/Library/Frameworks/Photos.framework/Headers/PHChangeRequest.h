/* cerise: PHChangeRequest and PHAssetChangeRequest, which add assets to the
   photo library inside -[PHPhotoLibrary performChanges:completionHandler:].
   Written from Apple's Photos documentation. */
#import <Foundation/Foundation.h>
#import <Photos/PhotosTypes.h>
#import <Photos/PHObject.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage, PHAsset;

API_AVAILABLE(ios(13))
@interface PHChangeRequest : NSObject
@end

API_AVAILABLE(ios(8))
@interface PHAssetChangeRequest : PHChangeRequest
+ (instancetype)creationRequestForAssetFromImage:(UIImage *)image;
+ (nullable instancetype)creationRequestForAssetFromImageAtFileURL:(NSURL *)fileURL;
+ (nullable instancetype)creationRequestForAssetFromVideoAtFileURL:(NSURL *)fileURL;
+ (instancetype)changeRequestForAsset:(PHAsset *)asset;
+ (void)deleteAssets:(id<NSFastEnumeration>)assets;
@property (nonatomic, strong, readonly, nullable) PHObjectPlaceholder *placeholderForCreatedAsset;
@property (nonatomic, strong, nullable) NSDate *creationDate;
@property (nonatomic, assign, getter=isFavorite) BOOL favorite;
@property (nonatomic, assign, getter=isHidden) BOOL hidden;
@end
NS_ASSUME_NONNULL_END
