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

/* Options for a resource added to a new asset. */
API_AVAILABLE(ios(9))
@interface PHAssetResourceCreationOptions : NSObject <NSCopying>
@property (nonatomic, copy, nullable) NSString *originalFilename;
@property (nonatomic, copy, nullable) NSString *uniformTypeIdentifier;
@property (nonatomic, assign) BOOL shouldMoveFile;
@end

/* Builds a new asset from data or files, one resource at a time. */
API_AVAILABLE(ios(9))
@interface PHAssetCreationRequest : PHAssetChangeRequest
+ (instancetype)creationRequestForAsset NS_SWIFT_NAME(forAsset());
+ (BOOL)supportsAssetResourceTypes:(NSArray<NSNumber *> *)types;
- (void)addResourceWithType:(PHAssetResourceType)type fileURL:(NSURL *)fileURL options:(nullable PHAssetResourceCreationOptions *)options;
- (void)addResourceWithType:(PHAssetResourceType)type data:(NSData *)data options:(nullable PHAssetResourceCreationOptions *)options;
@end
NS_ASSUME_NONNULL_END
