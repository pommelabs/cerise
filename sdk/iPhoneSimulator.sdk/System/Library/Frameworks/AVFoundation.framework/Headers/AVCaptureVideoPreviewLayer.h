/* cerise: AVCaptureVideoPreviewLayer. */
#import <QuartzCore/QuartzCore.h>
#import <AVFoundation/AVAnimation.h>
#import <AVFoundation/AVCaptureSession.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface AVCaptureVideoPreviewLayer : CALayer
+ (instancetype)layerWithSession:(AVCaptureSession *)session;
- (instancetype)initWithSession:(AVCaptureSession *)session;
+ (instancetype)layerWithSessionWithNoConnection:(AVCaptureSession *)session;
- (instancetype)initWithSessionWithNoConnection:(AVCaptureSession *)session;
@property (nonatomic, retain, nullable) AVCaptureSession *session;
- (void)setSessionWithNoConnection:(AVCaptureSession *)session;
@property (nonatomic, readonly, nullable) AVCaptureConnection *connection API_AVAILABLE(ios(6.0));
@property (copy) AVLayerVideoGravity videoGravity;
@property (nonatomic, readonly, getter=isPreviewing) BOOL previewing API_AVAILABLE(ios(13.0));
- (CGPoint)captureDevicePointOfInterestForPoint:(CGPoint)pointInLayer;
- (CGPoint)pointForCaptureDevicePointOfInterest:(CGPoint)captureDevicePointOfInterest;
- (CGRect)metadataOutputRectOfInterestForRect:(CGRect)rectInLayerCoordinates;
- (CGRect)rectForMetadataOutputRectOfInterest:(CGRect)rectInMetadataOutputCoordinates;
@end
NS_ASSUME_NONNULL_END
