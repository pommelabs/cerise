/* cerise: MTLCommandQueue and MTLCommandBuffer. Values from Apple's Metal
   documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLDevice, MTLDrawable, MTLEvent, MTLCommandQueue;
@protocol MTLRenderCommandEncoder, MTLBlitCommandEncoder, MTLComputeCommandEncoder, MTLParallelRenderCommandEncoder;
@class MTLRenderPassDescriptor, MTLCommandBufferDescriptor, MTLBlitPassDescriptor;
typedef NS_ENUM(NSUInteger, MTLCommandBufferStatus) {
    MTLCommandBufferStatusNotEnqueued = 0,
    MTLCommandBufferStatusEnqueued = 1,
    MTLCommandBufferStatusCommitted = 2,
    MTLCommandBufferStatusScheduled = 3,
    MTLCommandBufferStatusCompleted = 4,
    MTLCommandBufferStatusError = 5,
} API_AVAILABLE(ios(8.0));
MTL_EXTERN NSErrorDomain const MTLCommandBufferErrorDomain API_AVAILABLE(ios(8.0));
typedef NS_ENUM(NSUInteger, MTLCommandBufferError) {
    MTLCommandBufferErrorNone = 0,
    MTLCommandBufferErrorInternal = 1,
    MTLCommandBufferErrorTimeout = 2,
    MTLCommandBufferErrorPageFault = 3,
    MTLCommandBufferErrorAccessRevoked = 4,
    MTLCommandBufferErrorNotPermitted = 7,
    MTLCommandBufferErrorOutOfMemory = 8,
    MTLCommandBufferErrorInvalidResource = 9,
    MTLCommandBufferErrorMemoryless API_AVAILABLE(ios(12.0)) = 10,
    MTLCommandBufferErrorStackOverflow API_AVAILABLE(ios(12.0)) = 12,
} API_AVAILABLE(ios(8.0));
typedef NS_OPTIONS(NSUInteger, MTLCommandBufferErrorOption) {
    MTLCommandBufferErrorOptionNone = 0,
    MTLCommandBufferErrorOptionEncoderExecutionStatus = 1 << 0,
} API_AVAILABLE(ios(14.0));
@protocol MTLCommandBuffer;
typedef void (^MTLCommandBufferHandler)(id<MTLCommandBuffer>);
API_AVAILABLE(ios(8.0))
@protocol MTLCommandBuffer <NSObject>
@property (readonly) id<MTLDevice> device;
@property (readonly) id<MTLCommandQueue> commandQueue;
@property (readonly) BOOL retainedReferences;
@property (readonly) MTLCommandBufferErrorOption errorOptions API_AVAILABLE(ios(14.0));
@property (nullable, copy, atomic) NSString *label;
@property (readonly) CFTimeInterval kernelStartTime API_AVAILABLE(ios(10.3));
@property (readonly) CFTimeInterval kernelEndTime API_AVAILABLE(ios(10.3));
@property (readonly) CFTimeInterval GPUStartTime API_AVAILABLE(ios(10.3));
@property (readonly) CFTimeInterval GPUEndTime API_AVAILABLE(ios(10.3));
- (void)enqueue;
- (void)commit;
- (void)addScheduledHandler:(MTLCommandBufferHandler)block;
- (void)presentDrawable:(id<MTLDrawable>)drawable;
- (void)presentDrawable:(id<MTLDrawable>)drawable atTime:(CFTimeInterval)presentationTime;
- (void)presentDrawable:(id<MTLDrawable>)drawable afterMinimumDuration:(CFTimeInterval)duration API_AVAILABLE(ios(10.3));
- (void)waitUntilScheduled;
- (void)addCompletedHandler:(MTLCommandBufferHandler)block;
- (void)waitUntilCompleted;
@property (readonly) MTLCommandBufferStatus status;
@property (nullable, readonly) NSError *error;
- (nullable id<MTLBlitCommandEncoder>)blitCommandEncoder NS_SWIFT_NAME(makeBlitCommandEncoder());
- (nullable id<MTLRenderCommandEncoder>)renderCommandEncoderWithDescriptor:(MTLRenderPassDescriptor *)renderPassDescriptor NS_SWIFT_NAME(makeRenderCommandEncoder(descriptor:));
- (nullable id<MTLComputeCommandEncoder>)computeCommandEncoder NS_SWIFT_NAME(makeComputeCommandEncoder());
- (nullable id<MTLBlitCommandEncoder>)blitCommandEncoderWithDescriptor:(MTLBlitPassDescriptor *)blitPassDescriptor API_AVAILABLE(ios(14.0)) NS_SWIFT_NAME(makeBlitCommandEncoder(descriptor:));
- (void)encodeWaitForEvent:(id<MTLEvent>)event value:(uint64_t)value API_AVAILABLE(ios(12.0));
- (void)encodeSignalEvent:(id<MTLEvent>)event value:(uint64_t)value API_AVAILABLE(ios(12.0));
- (void)pushDebugGroup:(NSString *)string API_AVAILABLE(ios(13.0));
- (void)popDebugGroup API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(8.0))
@protocol MTLCommandQueue <NSObject>
@property (nullable, copy, atomic) NSString *label;
@property (readonly) id<MTLDevice> device;
- (nullable id<MTLCommandBuffer>)commandBuffer NS_SWIFT_NAME(makeCommandBuffer());
- (nullable id<MTLCommandBuffer>)commandBufferWithDescriptor:(MTLCommandBufferDescriptor *)descriptor API_AVAILABLE(ios(14.0)) NS_SWIFT_NAME(makeCommandBuffer(descriptor:));
- (nullable id<MTLCommandBuffer>)commandBufferWithUnretainedReferences NS_SWIFT_NAME(makeCommandBufferWithUnretainedReferences());
- (void)insertDebugCaptureBoundary API_DEPRECATED("Use MTLCaptureScope instead", ios(8.0, 11.0));
@end
NS_ASSUME_NONNULL_END
