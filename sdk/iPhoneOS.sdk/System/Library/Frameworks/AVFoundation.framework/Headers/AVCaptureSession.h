/* cerise: AVCaptureSession, AVCaptureInput and AVCaptureOutput. */
#import <Foundation/Foundation.h>
#import <AVFoundation/AVCaptureDevice.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *AVCaptureSessionPreset NS_TYPED_ENUM NS_SWIFT_NAME(AVCaptureSession.Preset);
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetPhoto API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetHigh API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetMedium API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetLow API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPreset1280x720 NS_SWIFT_NAME(hd1280x720) API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPreset1920x1080 NS_SWIFT_NAME(hd1920x1080) API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetInputPriority API_AVAILABLE(ios(7.0));
API_AVAILABLE(ios(4.0))
@interface AVCaptureInput : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

/* An input that delivers media from a capture device. */
API_AVAILABLE(ios(4.0))
@interface AVCaptureDeviceInput : AVCaptureInput
+ (nullable instancetype)deviceInputWithDevice:(AVCaptureDevice *)device error:(NSError *_Nullable *_Nullable)outError;
- (nullable instancetype)initWithDevice:(AVCaptureDevice *)device error:(NSError *_Nullable *_Nullable)outError;
@property (nonatomic, readonly) AVCaptureDevice *device;
@end
API_AVAILABLE(ios(4.0))
@interface AVCaptureOutput : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

/* How video from a connection is turned. */
typedef NS_ENUM(NSInteger, AVCaptureVideoOrientation) {
    AVCaptureVideoOrientationPortrait = 1,
    AVCaptureVideoOrientationPortraitUpsideDown = 2,
    AVCaptureVideoOrientationLandscapeRight = 3,
    AVCaptureVideoOrientationLandscapeLeft = 4,
} API_DEPRECATED("Use videoRotationAngle instead", ios(4.0, 17.0));

@class AVCaptureVideoPreviewLayer;

/* A link between capture inputs and an output or a preview layer. */
API_AVAILABLE(ios(4.0))
@interface AVCaptureConnection : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, readonly, nullable) AVCaptureOutput *output;
@property (nonatomic, readonly, nullable) AVCaptureVideoPreviewLayer *videoPreviewLayer API_AVAILABLE(ios(6.0));
@property (nonatomic, getter=isEnabled) BOOL enabled;
@property (nonatomic, readonly, getter=isActive) BOOL active;
@property (nonatomic, readonly, getter=isVideoMirroringSupported) BOOL supportsVideoMirroring;
@property (nonatomic) BOOL automaticallyAdjustsVideoMirroring API_AVAILABLE(ios(6.0));
@property (nonatomic, getter=isVideoMirrored) BOOL videoMirrored;
@property (nonatomic, readonly, getter=isVideoOrientationSupported) BOOL supportsVideoOrientation API_DEPRECATED("Use isVideoRotationAngleSupported: instead", ios(4.0, 17.0));
@property (nonatomic) AVCaptureVideoOrientation videoOrientation API_DEPRECATED("Use videoRotationAngle instead", ios(4.0, 17.0));
- (BOOL)isVideoRotationAngleSupported:(CGFloat)videoRotationAngle API_AVAILABLE(ios(17.0));
@property (nonatomic) CGFloat videoRotationAngle API_AVAILABLE(ios(17.0));
@end
API_AVAILABLE(ios(4.0))
@interface AVCaptureSession : NSObject
- (BOOL)canSetSessionPreset:(AVCaptureSessionPreset)preset;
@property (nonatomic, copy) AVCaptureSessionPreset sessionPreset;
@property (nonatomic, readonly) NSArray<__kindof AVCaptureInput *> *inputs;
- (BOOL)canAddInput:(AVCaptureInput *)input;
- (void)addInput:(AVCaptureInput *)input;
- (void)removeInput:(AVCaptureInput *)input;
@property (nonatomic, readonly) NSArray<__kindof AVCaptureOutput *> *outputs;
- (BOOL)canAddOutput:(AVCaptureOutput *)output;
- (void)addOutput:(AVCaptureOutput *)output;
- (void)removeOutput:(AVCaptureOutput *)output;
- (void)beginConfiguration;
- (void)commitConfiguration;
@property (nonatomic, readonly, getter=isRunning) BOOL running;
@property (nonatomic, readonly, getter=isInterrupted) BOOL interrupted;
- (void)startRunning;
- (void)stopRunning;
@end
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionRuntimeErrorNotification NS_SWIFT_NAME(AVCaptureSession.runtimeErrorNotification) API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionDidStartRunningNotification NS_SWIFT_NAME(AVCaptureSession.didStartRunningNotification) API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionDidStopRunningNotification NS_SWIFT_NAME(AVCaptureSession.didStopRunningNotification) API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionWasInterruptedNotification NS_SWIFT_NAME(AVCaptureSession.wasInterruptedNotification) API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionInterruptionEndedNotification NS_SWIFT_NAME(AVCaptureSession.interruptionEndedNotification) API_AVAILABLE(ios(4.0));
NS_ASSUME_NONNULL_END
