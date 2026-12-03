/* cerise: PhotosTypes, the enums shared across Photos. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

typedef NS_ENUM(NSInteger, PHAssetMediaType) {
  PHAssetMediaTypeUnknown = 0,
  PHAssetMediaTypeImage = 1,
  PHAssetMediaTypeVideo = 2,
  PHAssetMediaTypeAudio = 3,
} API_AVAILABLE(ios(8));

typedef NS_OPTIONS(NSUInteger, PHAssetMediaSubtype) {
  PHAssetMediaSubtypeNone = 0,
  PHAssetMediaSubtypePhotoPanorama = (1UL << 0),
  PHAssetMediaSubtypePhotoHDR = (1UL << 1),
  PHAssetMediaSubtypePhotoScreenshot = (1UL << 2),
  PHAssetMediaSubtypePhotoLive = (1UL << 3),
  PHAssetMediaSubtypePhotoDepthEffect = (1UL << 4),
  PHAssetMediaSubtypeVideoStreamed = (1UL << 16),
  PHAssetMediaSubtypeVideoHighFrameRate = (1UL << 17),
  PHAssetMediaSubtypeVideoTimelapse = (1UL << 18),
} API_AVAILABLE(ios(8));

typedef NS_ENUM(NSInteger, PHAssetResourceType) {
  PHAssetResourceTypePhoto = 1,
  PHAssetResourceTypeVideo = 2,
  PHAssetResourceTypeAudio = 3,
  PHAssetResourceTypeAlternatePhoto = 4,
  PHAssetResourceTypeFullSizePhoto = 5,
  PHAssetResourceTypeFullSizeVideo = 6,
  PHAssetResourceTypeAdjustmentData = 7,
  PHAssetResourceTypeAdjustmentBasePhoto = 8,
  PHAssetResourceTypePairedVideo = 9,
  PHAssetResourceTypeFullSizePairedVideo = 10,
  PHAssetResourceTypeAdjustmentBasePairedVideo = 11,
  PHAssetResourceTypeAdjustmentBaseVideo = 12,
} API_AVAILABLE(ios(9));

typedef NS_ENUM(NSInteger, PHAuthorizationStatus) {
  PHAuthorizationStatusNotDetermined = 0,
  PHAuthorizationStatusRestricted = 1,
  PHAuthorizationStatusDenied = 2,
  PHAuthorizationStatusAuthorized = 3,
  PHAuthorizationStatusLimited API_AVAILABLE(ios(14)) = 4,
};

typedef NS_ENUM(NSInteger, PHAccessLevel) {
  PHAccessLevelAddOnly = 1,
  PHAccessLevelReadWrite = 2,
} API_AVAILABLE(ios(14));

NS_ASSUME_NONNULL_END
