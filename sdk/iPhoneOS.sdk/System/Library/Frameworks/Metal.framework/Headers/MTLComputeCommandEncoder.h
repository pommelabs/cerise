/* cerise: MTLComputeCommandEncoder. From Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
#import <Metal/MTLTypes.h>
#import <Metal/MTLCommandEncoder.h>
#import <Metal/MTLResource.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLBuffer, MTLTexture, MTLSamplerState, MTLComputePipelineState, MTLFence;
typedef NS_ENUM(NSUInteger, MTLDispatchType) {
    MTLDispatchTypeSerial = 0,
    MTLDispatchTypeConcurrent = 1,
} API_AVAILABLE(ios(12.0));
API_AVAILABLE(ios(8.0))
@protocol MTLComputeCommandEncoder <MTLCommandEncoder>
@property (readonly) MTLDispatchType dispatchType API_AVAILABLE(ios(12.0));
- (void)setComputePipelineState:(id<MTLComputePipelineState>)state;
- (void)setBytes:(const void *)bytes length:(NSUInteger)length atIndex:(NSUInteger)index API_AVAILABLE(ios(8.3)) NS_SWIFT_NAME(setBytes(_:length:index:));
- (void)setBuffer:(nullable id<MTLBuffer>)buffer offset:(NSUInteger)offset atIndex:(NSUInteger)index NS_SWIFT_NAME(setBuffer(_:offset:index:));
- (void)setBufferOffset:(NSUInteger)offset atIndex:(NSUInteger)index API_AVAILABLE(ios(8.3)) NS_SWIFT_NAME(setBufferOffset(_:index:));
- (void)setBuffers:(const id<MTLBuffer> __nullable [__nonnull])buffers offsets:(const NSUInteger [__nonnull])offsets withRange:(NSRange)range;
- (void)setTexture:(nullable id<MTLTexture>)texture atIndex:(NSUInteger)index NS_SWIFT_NAME(setTexture(_:index:));
- (void)setSamplerState:(nullable id<MTLSamplerState>)sampler atIndex:(NSUInteger)index NS_SWIFT_NAME(setSamplerState(_:index:));
- (void)setThreadgroupMemoryLength:(NSUInteger)length atIndex:(NSUInteger)index NS_SWIFT_NAME(setThreadgroupMemoryLength(_:index:));
- (void)dispatchThreadgroups:(MTLSize)threadgroupsPerGrid threadsPerThreadgroup:(MTLSize)threadsPerThreadgroup NS_SWIFT_NAME(dispatchThreadgroups(_:threadsPerThreadgroup:));
- (void)dispatchThreads:(MTLSize)threadsPerGrid threadsPerThreadgroup:(MTLSize)threadsPerThreadgroup API_AVAILABLE(ios(11.0)) NS_SWIFT_NAME(dispatchThreads(_:threadsPerThreadgroup:));
- (void)useResource:(id<MTLResource>)resource usage:(MTLResourceUsage)usage API_AVAILABLE(ios(11.0));
- (void)memoryBarrierWithScope:(MTLBarrierScope)scope API_AVAILABLE(ios(12.0));
- (void)memoryBarrierWithResources:(const id<MTLResource> __nonnull [__nonnull])resources count:(NSUInteger)count API_AVAILABLE(ios(12.0));
- (void)updateFence:(id<MTLFence>)fence API_AVAILABLE(ios(10.0));
- (void)waitForFence:(id<MTLFence>)fence API_AVAILABLE(ios(10.0));
@end
NS_ASSUME_NONNULL_END
