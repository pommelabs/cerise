/* cerise: AVCaptureVideoPreviewLayer. */
#import <QuartzCore/QuartzCore.h>
#import <AVFoundation/AVCaptureSession.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *AVLayerVideoGravity NS_TYPED_ENUM;
FOUNDATION_EXPORT AVLayerVideoGravity const AVLayerVideoGravityResizeAspect;
FOUNDATION_EXPORT AVLayerVideoGravity const AVLayerVideoGravityResizeAspectFill;
FOUNDATION_EXPORT AVLayerVideoGravity const AVLayerVideoGravityResize;
API_AVAILABLE(ios(4.0))
@interface AVCaptureVideoPreviewLayer : CALayer
+ (instancetype)layerWithSession:(AVCaptureSession *)session;
- (instancetype)initWithSession:(AVCaptureSession *)session;
+ (instancetype)layerWithSessionWithNoConnection:(AVCaptureSession *)session;
- (instancetype)initWithSessionWithNoConnection:(AVCaptureSession *)session;
@property (nonatomic, retain, nullable) AVCaptureSession *session;
- (void)setSessionWithNoConnection:(AVCaptureSession *)session;
@property (copy) AVLayerVideoGravity videoGravity;
@property (nonatomic, readonly, getter=isPreviewing) BOOL previewing API_AVAILABLE(ios(13.0));
- (CGPoint)captureDevicePointOfInterestForPoint:(CGPoint)pointInLayer;
- (CGPoint)pointForCaptureDevicePointOfInterest:(CGPoint)captureDevicePointOfInterest;
- (CGRect)metadataOutputRectOfInterestForRect:(CGRect)rectInLayerCoordinates;
- (CGRect)rectForMetadataOutputRectOfInterest:(CGRect)rectInMetadataOutputCoordinates;
@end
NS_ASSUME_NONNULL_END
