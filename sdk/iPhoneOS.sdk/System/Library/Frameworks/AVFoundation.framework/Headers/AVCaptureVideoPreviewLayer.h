/* cerise: AVCaptureVideoPreviewLayer. */
#import <QuartzCore/QuartzCore.h>
#import <AVFoundation/AVAnimation.h>
#import <AVFoundation/AVCaptureSession.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface AVCaptureVideoPreviewLayer : CALayer
+ (instancetype)layerWithSession:(AVCaptureSession *)session;
- (instancetype)initWithSession:(AVCaptureSession *)session;
+ (instancetype)layerWithSessionWithNoConnection:(AVCaptureSession *)session API_AVAILABLE(ios(8.0));
- (instancetype)initWithSessionWithNoConnection:(AVCaptureSession *)session API_AVAILABLE(ios(8.0));
@property (nonatomic, retain, nullable) AVCaptureSession *session;
- (void)setSessionWithNoConnection:(AVCaptureSession *)session API_AVAILABLE(ios(8.0));
@property (nonatomic, readonly, nullable) AVCaptureConnection *connection API_AVAILABLE(ios(6.0));
@property (copy) AVLayerVideoGravity videoGravity;
@property (nonatomic, readonly, getter=isPreviewing) BOOL previewing API_AVAILABLE(ios(13.0));
- (CGPoint)captureDevicePointOfInterestForPoint:(CGPoint)pointInLayer API_AVAILABLE(ios(6.0));
- (CGPoint)pointForCaptureDevicePointOfInterest:(CGPoint)captureDevicePointOfInterest API_AVAILABLE(ios(6.0));
- (CGRect)metadataOutputRectOfInterestForRect:(CGRect)rectInLayerCoordinates API_AVAILABLE(ios(7.0));
- (CGRect)rectForMetadataOutputRectOfInterest:(CGRect)rectInMetadataOutputCoordinates API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
