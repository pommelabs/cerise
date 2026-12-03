/* cerise: MTLCaptureManager, which records GPU work for debugging. A
   subset. Written from Apple's MTLCaptureManager documentation. */
#import <Metal/MTLDefines.h>
@class MTLCaptureDescriptor;
NS_ASSUME_NONNULL_BEGIN
MTL_EXPORT API_AVAILABLE(ios(11.0))
@interface MTLCaptureManager : NSObject
+ (MTLCaptureManager *)sharedCaptureManager;
- (instancetype)init NS_UNAVAILABLE;
- (BOOL)startCaptureWithDescriptor:(MTLCaptureDescriptor *)descriptor error:(__autoreleasing NSError *_Nullable *_Nullable)error API_AVAILABLE(ios(13.0));
- (void)stopCapture;
@property (readonly) BOOL isCapturing;
@end
NS_ASSUME_NONNULL_END
