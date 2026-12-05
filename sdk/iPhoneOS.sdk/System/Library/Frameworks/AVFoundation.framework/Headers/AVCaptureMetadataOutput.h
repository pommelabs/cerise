/* cerise: AVCaptureMetadataOutput, the capture output that reports faces
   and machine-readable codes to a delegate. Written from Apple's public
   AVFoundation documentation. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <AVFoundation/AVCaptureSession.h>
#import <AVFoundation/AVMetadataObject.h>
NS_ASSUME_NONNULL_BEGIN

@protocol AVCaptureMetadataOutputObjectsDelegate;

API_AVAILABLE(ios(6.0))
@interface AVCaptureMetadataOutput : AVCaptureOutput
- (instancetype)init;
+ (instancetype)new;
- (void)setMetadataObjectsDelegate:(nullable id<AVCaptureMetadataOutputObjectsDelegate>)objectsDelegate queue:(nullable dispatch_queue_t)objectsCallbackQueue;
@property (nonatomic, readonly, nullable) id<AVCaptureMetadataOutputObjectsDelegate> metadataObjectsDelegate;
@property (nonatomic, readonly, nullable) dispatch_queue_t metadataObjectsCallbackQueue;
@property (nonatomic, readonly) NSArray<AVMetadataObjectType> *availableMetadataObjectTypes;
@property (nonatomic, copy, null_resettable) NSArray<AVMetadataObjectType> *metadataObjectTypes;
@property (nonatomic) CGRect rectOfInterest API_AVAILABLE(ios(7.0));
@end

API_AVAILABLE(ios(6.0))
@protocol AVCaptureMetadataOutputObjectsDelegate <NSObject>
@optional
- (void)captureOutput:(AVCaptureMetadataOutput *)output didOutputMetadataObjects:(NSArray<__kindof AVMetadataObject *> *)metadataObjects fromConnection:(AVCaptureConnection *)connection NS_SWIFT_NAME(metadataOutput(_:didOutput:from:));
@end

NS_ASSUME_NONNULL_END
