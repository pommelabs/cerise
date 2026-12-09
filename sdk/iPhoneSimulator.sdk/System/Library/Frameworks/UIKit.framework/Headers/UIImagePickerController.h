/* cerise: UIImagePickerController, the system's photo library and camera
   picker, with its delegate and the keys of the info dictionary it returns.
   Written from Apple's public UIKit documentation. */
#import <UIKit/UINavigationController.h>
#import <UIKit/UIImage.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIImagePickerControllerSourceType) {
    UIImagePickerControllerSourceTypePhotoLibrary API_DEPRECATED("Use PHPickerViewController", ios(2, 100000)),
    UIImagePickerControllerSourceTypeCamera,
    UIImagePickerControllerSourceTypeSavedPhotosAlbum API_DEPRECATED("Use PHPickerViewController", ios(2, 100000)),
} NS_SWIFT_NAME(UIImagePickerController.SourceType);
typedef NS_ENUM(NSInteger, UIImagePickerControllerQualityType) {
    UIImagePickerControllerQualityTypeHigh = 0,
    UIImagePickerControllerQualityTypeMedium = 1,
    UIImagePickerControllerQualityTypeLow = 2,
    UIImagePickerControllerQualityType640x480 = 3,
    UIImagePickerControllerQualityTypeIFrame1280x720 = 4,
    UIImagePickerControllerQualityTypeIFrame960x540 = 5,
} NS_SWIFT_NAME(UIImagePickerController.QualityType);
typedef NS_ENUM(NSInteger, UIImagePickerControllerCameraCaptureMode) {
    UIImagePickerControllerCameraCaptureModePhoto,
    UIImagePickerControllerCameraCaptureModeVideo,
} NS_SWIFT_NAME(UIImagePickerController.CameraCaptureMode);
typedef NS_ENUM(NSInteger, UIImagePickerControllerCameraDevice) {
    UIImagePickerControllerCameraDeviceRear,
    UIImagePickerControllerCameraDeviceFront,
} NS_SWIFT_NAME(UIImagePickerController.CameraDevice);
typedef NS_ENUM(NSInteger, UIImagePickerControllerCameraFlashMode) {
    UIImagePickerControllerCameraFlashModeOff = -1,
    UIImagePickerControllerCameraFlashModeAuto = 0,
    UIImagePickerControllerCameraFlashModeOn = 1,
} NS_SWIFT_NAME(UIImagePickerController.CameraFlashMode);
typedef NS_ENUM(NSInteger, UIImagePickerControllerImageURLExportPreset) {
    UIImagePickerControllerImageURLExportPresetCompatible = 0,
    UIImagePickerControllerImageURLExportPresetCurrent,
} NS_SWIFT_NAME(UIImagePickerController.ImageURLExportPreset) API_AVAILABLE(ios(11.0));

typedef NSString *UIImagePickerControllerInfoKey NS_TYPED_ENUM;
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerMediaType;
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerOriginalImage;
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerEditedImage;
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerCropRect;
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerMediaURL;
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerReferenceURL API_DEPRECATED("Use UIImagePickerControllerPHAsset", ios(4.1, 11.0));
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerMediaMetadata API_AVAILABLE(ios(4.1));
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerLivePhoto API_AVAILABLE(ios(9.1));
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerPHAsset API_DEPRECATED("Use PHPickerViewController", ios(11.0, 100000));
UIKIT_EXTERN UIImagePickerControllerInfoKey const UIImagePickerControllerImageURL API_AVAILABLE(ios(11.0));

@protocol UIImagePickerControllerDelegate;

UIKIT_EXTERN API_AVAILABLE(ios(2.0))
@interface UIImagePickerController : UINavigationController <NSCoding>
+ (BOOL)isSourceTypeAvailable:(UIImagePickerControllerSourceType)sourceType;
+ (nullable NSArray<NSString *> *)availableMediaTypesForSourceType:(UIImagePickerControllerSourceType)sourceType;
+ (BOOL)isCameraDeviceAvailable:(UIImagePickerControllerCameraDevice)cameraDevice API_AVAILABLE(ios(4.0));
+ (BOOL)isFlashAvailableForCameraDevice:(UIImagePickerControllerCameraDevice)cameraDevice API_AVAILABLE(ios(4.0));
@property (nullable, nonatomic, weak) id<UINavigationControllerDelegate, UIImagePickerControllerDelegate> delegate;
@property (nonatomic) UIImagePickerControllerSourceType sourceType;
@property (nonatomic, copy) NSArray<NSString *> *mediaTypes;
@property (nonatomic) BOOL allowsEditing;
@property (nonatomic) BOOL allowsImageEditing API_DEPRECATED_WITH_REPLACEMENT("allowsEditing", ios(2.0, 3.1));
@property (nonatomic) UIImagePickerControllerQualityType videoQuality;
@property (nonatomic) NSTimeInterval videoMaximumDuration;
@property (nonatomic) BOOL showsCameraControls;
@property (nullable, nonatomic, strong) __kindof UIView *cameraOverlayView;
@property (nonatomic) CGAffineTransform cameraViewTransform;
@property (nonatomic) UIImagePickerControllerCameraCaptureMode cameraCaptureMode API_AVAILABLE(ios(4.0));
@property (nonatomic) UIImagePickerControllerCameraDevice cameraDevice API_AVAILABLE(ios(4.0));
@property (nonatomic) UIImagePickerControllerCameraFlashMode cameraFlashMode API_AVAILABLE(ios(4.0));
@property (nonatomic) UIImagePickerControllerImageURLExportPreset imageExportPreset API_AVAILABLE(ios(11.0));
- (void)takePicture;
- (BOOL)startVideoCapture API_AVAILABLE(ios(4.0));
- (void)stopVideoCapture API_AVAILABLE(ios(4.0));
@end

NS_SWIFT_UI_ACTOR
@protocol UIImagePickerControllerDelegate <NSObject>
@optional
- (void)imagePickerController:(UIImagePickerController *)picker didFinishPickingMediaWithInfo:(NSDictionary<UIImagePickerControllerInfoKey, id> *)info;
- (void)imagePickerControllerDidCancel:(UIImagePickerController *)picker;
@end

UIKIT_EXTERN void UIImageWriteToSavedPhotosAlbum(UIImage *image, id _Nullable completionTarget, SEL _Nullable completionSelector, void *_Nullable contextInfo);
UIKIT_EXTERN BOOL UIVideoAtPathIsCompatibleWithSavedPhotosAlbum(NSString *videoPath);
UIKIT_EXTERN void UISaveVideoAtPathToSavedPhotosAlbum(NSString *videoPath, id _Nullable completionTarget, SEL _Nullable completionSelector, void *_Nullable contextInfo);
NS_ASSUME_NONNULL_END
