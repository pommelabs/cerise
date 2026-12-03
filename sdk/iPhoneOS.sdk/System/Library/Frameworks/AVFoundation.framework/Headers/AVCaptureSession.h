/* cerise: AVCaptureSession, AVCaptureInput and AVCaptureOutput. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *AVCaptureSessionPreset NS_TYPED_ENUM;
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetPhoto;
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetHigh;
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetMedium;
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetLow;
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPreset1280x720;
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPreset1920x1080;
FOUNDATION_EXPORT AVCaptureSessionPreset const AVCaptureSessionPresetInputPriority;
API_AVAILABLE(ios(4.0))
@interface AVCaptureInput : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(4.0))
@interface AVCaptureOutput : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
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
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionRuntimeErrorNotification;
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionDidStartRunningNotification;
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionDidStopRunningNotification;
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionWasInterruptedNotification;
FOUNDATION_EXPORT NSNotificationName const AVCaptureSessionInterruptionEndedNotification;
NS_ASSUME_NONNULL_END
