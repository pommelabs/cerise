/* cerise: PHAssetResource, one data resource of an asset. */
#import <Foundation/Foundation.h>
#import <Photos/PhotosTypes.h>
@class PHAsset;
NS_ASSUME_NONNULL_BEGIN

API_AVAILABLE(ios(9))
@interface PHAssetResource : NSObject
@property (nonatomic, assign, readonly) PHAssetResourceType type;
@property (nonatomic, copy, readonly) NSString *assetLocalIdentifier;
@property (nonatomic, copy, readonly) NSString *uniformTypeIdentifier;
@property (nonatomic, copy, readonly) NSString *originalFilename;
+ (NSArray<PHAssetResource *> *)assetResourcesForAsset:(PHAsset *)asset;
@end

NS_ASSUME_NONNULL_END
