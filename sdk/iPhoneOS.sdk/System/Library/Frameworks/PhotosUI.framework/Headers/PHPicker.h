/* cerise: the system photo picker: PHPickerFilter chooses the kinds of
   asset shown, PHPickerConfiguration sets it up, PHPickerViewController
   presents it, and PHPickerResult carries each picked item back. */
#import <UIKit/UIKit.h>
#import <Photos/Photos.h>
#import <PhotosUI/PhotosUIDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, PHPickerConfigurationAssetRepresentationMode) {
    PHPickerConfigurationAssetRepresentationModeAutomatic = 0,
    PHPickerConfigurationAssetRepresentationModeCurrent = 1,
    PHPickerConfigurationAssetRepresentationModeCompatible = 2,
} NS_SWIFT_NAME(PHPickerConfiguration.AssetRepresentationMode) API_AVAILABLE(ios(14.0));
typedef NS_ENUM(NSInteger, PHPickerConfigurationSelection) {
    PHPickerConfigurationSelectionDefault = 0,
    PHPickerConfigurationSelectionOrdered = 1,
} NS_SWIFT_NAME(PHPickerConfiguration.Selection) API_AVAILABLE(ios(15.0));
PHOTOSUI_EXTERN API_AVAILABLE(ios(14.0))
@interface PHPickerFilter : NSObject <NSCopying>
@property (class, nonatomic, readonly) PHPickerFilter *imagesFilter NS_SWIFT_NAME(images);
@property (class, nonatomic, readonly) PHPickerFilter *videosFilter NS_SWIFT_NAME(videos);
@property (class, nonatomic, readonly) PHPickerFilter *livePhotosFilter NS_SWIFT_NAME(livePhotos);
+ (PHPickerFilter *)anyFilterMatchingSubfilters:(NSArray<PHPickerFilter *> *)subfilters NS_SWIFT_NAME(any(of:));
+ (PHPickerFilter *)allFilterMatchingSubfilters:(NSArray<PHPickerFilter *> *)subfilters API_AVAILABLE(ios(15.0)) NS_SWIFT_NAME(all(of:));
+ (PHPickerFilter *)notFilterOfSubfilter:(PHPickerFilter *)subfilter API_AVAILABLE(ios(15.0)) NS_SWIFT_NAME(not(_:));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
PHOTOSUI_EXTERN API_AVAILABLE(ios(14.0))
@interface PHPickerConfiguration : NSObject <NSCopying>
@property (nonatomic) PHPickerConfigurationAssetRepresentationMode preferredAssetRepresentationMode;
@property (nonatomic) PHPickerConfigurationSelection selection API_AVAILABLE(ios(15.0));
@property (nonatomic) NSInteger selectionLimit;
@property (nonatomic, copy, nullable) PHPickerFilter *filter;
@property (nonatomic, copy) NSArray<NSString *> *preselectedAssetIdentifiers API_AVAILABLE(ios(15.0));
- (instancetype)initWithPhotoLibrary:(PHPhotoLibrary *)photoLibrary;
- (instancetype)init;
@end
PHOTOSUI_EXTERN API_AVAILABLE(ios(14.0))
@interface PHPickerResult : NSObject
@property (nonatomic, readonly) NSItemProvider *itemProvider;
@property (nonatomic, readonly, nullable) NSString *assetIdentifier;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
@class PHPickerViewController;
API_AVAILABLE(ios(14.0))
NS_SWIFT_UI_ACTOR
@protocol PHPickerViewControllerDelegate <NSObject>
- (void)picker:(PHPickerViewController *)picker didFinishPicking:(NSArray<PHPickerResult *> *)results;
@end
PHOTOSUI_EXTERN API_AVAILABLE(ios(14.0))
@interface PHPickerViewController : UIViewController
@property (nonatomic, copy, readonly) PHPickerConfiguration *configuration;
@property (nonatomic, weak, nullable) id<PHPickerViewControllerDelegate> delegate;
- (instancetype)initWithConfiguration:(PHPickerConfiguration *)configuration NS_DESIGNATED_INITIALIZER;
- (void)deselectAssetsWithIdentifiers:(NSArray<NSString *> *)identifiers API_AVAILABLE(ios(16.0));
- (instancetype)initWithNibName:(nullable NSString *)nibNameOrNil bundle:(nullable NSBundle *)nibBundleOrNil NS_UNAVAILABLE;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
