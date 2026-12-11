/* cerise: MTLDevice, the GPU, and the objects it creates. Values from
   Apple's Metal documentation (developer.apple.com/documentation/metal). */
#import <Metal/MTLDefines.h>
#import <Metal/MTLTypes.h>
#import <Metal/MTLPixelFormat.h>
#import <Metal/MTLResource.h>
#import <Metal/MTLLibrary.h>
#import <IOSurface/IOSurfaceRef.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLBuffer, MTLTexture, MTLSamplerState, MTLDepthStencilState, MTLCommandQueue;
@protocol MTLRenderPipelineState, MTLComputePipelineState, MTLEvent, MTLSharedEvent, MTLFence;
@class MTLTextureDescriptor, MTLSamplerDescriptor, MTLDepthStencilDescriptor, MTLCompileOptions;
@class MTLRenderPipelineDescriptor, MTLComputePipelineDescriptor, MTLSharedEventHandle;

typedef NS_ENUM(NSInteger, MTLGPUFamily) {
    MTLGPUFamilyApple1 = 1001,
    MTLGPUFamilyApple2 = 1002,
    MTLGPUFamilyApple3 = 1003,
    MTLGPUFamilyApple4 = 1004,
    MTLGPUFamilyApple5 = 1005,
    MTLGPUFamilyApple6 = 1006,
    MTLGPUFamilyApple7 = 1007,
    MTLGPUFamilyApple8 = 1008,
    MTLGPUFamilyApple9 = 1009,
    MTLGPUFamilyMac2 = 2002,
    MTLGPUFamilyCommon1 = 3001,
    MTLGPUFamilyCommon2 = 3002,
    MTLGPUFamilyCommon3 = 3003,
    MTLGPUFamilyMetal3 = 5001,
} API_AVAILABLE(ios(13.0));
typedef NS_ENUM(NSUInteger, MTLReadWriteTextureTier) {
    MTLReadWriteTextureTierNone = 0,
    MTLReadWriteTextureTier1 = 1,
    MTLReadWriteTextureTier2 = 2,
} API_AVAILABLE(ios(11.0));
typedef NS_ENUM(NSUInteger, MTLArgumentBuffersTier) {
    MTLArgumentBuffersTier1 = 0,
    MTLArgumentBuffersTier2 = 1,
} API_AVAILABLE(ios(11.0));
typedef NS_OPTIONS(NSUInteger, MTLPipelineOption) {
    MTLPipelineOptionNone = 0,
    MTLPipelineOptionArgumentInfo = 1 << 0,
    MTLPipelineOptionBufferTypeInfo = 1 << 1,
} API_AVAILABLE(ios(8.0));

typedef void (^MTLNewLibraryCompletionHandler)(id<MTLLibrary> __nullable library, NSError * __nullable error);
typedef void (^MTLNewRenderPipelineStateCompletionHandler)(id<MTLRenderPipelineState> __nullable renderPipelineState, NSError * __nullable error);
typedef void (^MTLNewComputePipelineStateCompletionHandler)(id<MTLComputePipelineState> __nullable computePipelineState, NSError * __nullable error);

API_AVAILABLE(ios(8.0))
@protocol MTLDevice <NSObject>
@property (nonnull, readonly) NSString *name;
@property (readonly) uint64_t registryID API_AVAILABLE(ios(11.0));
@property (readonly) MTLSize maxThreadsPerThreadgroup API_AVAILABLE(ios(9.0));
@property (readonly) uint64_t recommendedMaxWorkingSetSize API_AVAILABLE(ios(16.0));
@property (readonly) NSUInteger currentAllocatedSize API_AVAILABLE(ios(11.0));
@property (readonly) BOOL hasUnifiedMemory API_AVAILABLE(ios(13.0));
@property (readonly) NSUInteger maxThreadgroupMemoryLength API_AVAILABLE(ios(11.0));
@property (readonly) NSUInteger maxArgumentBufferSamplerCount API_AVAILABLE(ios(14.0));
@property (readonly) NSUInteger maxBufferLength API_AVAILABLE(ios(12.0));
@property (readonly) MTLReadWriteTextureTier readWriteTextureSupport API_AVAILABLE(ios(11.0));
@property (readonly) MTLArgumentBuffersTier argumentBuffersSupport API_AVAILABLE(ios(11.0));
@property (readonly, getter=areProgrammableSamplePositionsSupported) BOOL programmableSamplePositionsSupported API_AVAILABLE(ios(11.0));
@property (readonly) BOOL supportsRaytracing API_AVAILABLE(ios(14.0));
@property (readonly) BOOL supports32BitFloatFiltering API_AVAILABLE(ios(14.0));
@property (readonly) BOOL supportsBCTextureCompression API_AVAILABLE(ios(16.4));
- (BOOL)supportsFamily:(MTLGPUFamily)gpuFamily API_AVAILABLE(ios(13.0));
- (BOOL)supportsTextureSampleCount:(NSUInteger)sampleCount API_AVAILABLE(ios(9.0));
- (NSUInteger)minimumLinearTextureAlignmentForPixelFormat:(MTLPixelFormat)format API_AVAILABLE(ios(11.0));
- (nullable id<MTLCommandQueue>)newCommandQueue NS_SWIFT_NAME(makeCommandQueue());
- (nullable id<MTLCommandQueue>)newCommandQueueWithMaxCommandBufferCount:(NSUInteger)maxCommandBufferCount NS_SWIFT_NAME(makeCommandQueue(maxCommandBufferCount:));
- (nullable id<MTLBuffer>)newBufferWithLength:(NSUInteger)length options:(MTLResourceOptions)options NS_SWIFT_NAME(makeBuffer(length:options:));
- (nullable id<MTLBuffer>)newBufferWithBytes:(const void *)pointer length:(NSUInteger)length options:(MTLResourceOptions)options NS_SWIFT_NAME(makeBuffer(bytes:length:options:));
- (nullable id<MTLBuffer>)newBufferWithBytesNoCopy:(void *)pointer length:(NSUInteger)length options:(MTLResourceOptions)options deallocator:(void (^ __nullable)(void *pointer, NSUInteger length))deallocator NS_SWIFT_NAME(makeBuffer(bytesNoCopy:length:options:deallocator:));
- (nullable id<MTLDepthStencilState>)newDepthStencilStateWithDescriptor:(MTLDepthStencilDescriptor *)descriptor NS_SWIFT_NAME(makeDepthStencilState(descriptor:));
- (nullable id<MTLTexture>)newTextureWithDescriptor:(MTLTextureDescriptor *)descriptor NS_SWIFT_NAME(makeTexture(descriptor:));
- (nullable id<MTLTexture>)newTextureWithDescriptor:(MTLTextureDescriptor *)descriptor iosurface:(IOSurfaceRef)iosurface plane:(NSUInteger)plane API_AVAILABLE(ios(11.0)) NS_SWIFT_NAME(makeTexture(descriptor:iosurface:plane:));
- (nullable id<MTLSamplerState>)newSamplerStateWithDescriptor:(MTLSamplerDescriptor *)descriptor NS_SWIFT_NAME(makeSamplerState(descriptor:));
- (nullable id<MTLLibrary>)newDefaultLibrary NS_SWIFT_NAME(makeDefaultLibrary());
- (nullable id<MTLLibrary>)newDefaultLibraryWithBundle:(NSBundle *)bundle error:(__autoreleasing NSError **)error API_AVAILABLE(ios(10.0)) NS_SWIFT_NAME(makeDefaultLibrary(bundle:));
- (nullable id<MTLLibrary>)newLibraryWithFile:(NSString *)filepath error:(__autoreleasing NSError **)error API_DEPRECATED("Use -newLibraryWithURL:error: instead", ios(8.0, 16.0)) NS_SWIFT_NAME(makeLibrary(filepath:));
- (nullable id<MTLLibrary>)newLibraryWithURL:(NSURL *)url error:(__autoreleasing NSError **)error API_AVAILABLE(ios(11.0)) NS_SWIFT_NAME(makeLibrary(URL:));
- (nullable id<MTLLibrary>)newLibraryWithData:(dispatch_data_t)data error:(__autoreleasing NSError **)error NS_SWIFT_NAME(makeLibrary(data:));
- (nullable id<MTLLibrary>)newLibraryWithSource:(NSString *)source options:(nullable MTLCompileOptions *)options error:(__autoreleasing NSError **)error NS_SWIFT_NAME(makeLibrary(source:options:));
- (void)newLibraryWithSource:(NSString *)source options:(nullable MTLCompileOptions *)options completionHandler:(MTLNewLibraryCompletionHandler)completionHandler NS_SWIFT_NAME(makeLibrary(source:options:completionHandler:));
- (nullable id<MTLRenderPipelineState>)newRenderPipelineStateWithDescriptor:(MTLRenderPipelineDescriptor *)descriptor error:(__autoreleasing NSError **)error NS_SWIFT_NAME(makeRenderPipelineState(descriptor:));
- (void)newRenderPipelineStateWithDescriptor:(MTLRenderPipelineDescriptor *)descriptor completionHandler:(MTLNewRenderPipelineStateCompletionHandler)completionHandler NS_SWIFT_NAME(makeRenderPipelineState(descriptor:completionHandler:));
- (nullable id<MTLComputePipelineState>)newComputePipelineStateWithFunction:(id<MTLFunction>)computeFunction error:(__autoreleasing NSError **)error NS_SWIFT_NAME(makeComputePipelineState(function:));
- (void)newComputePipelineStateWithFunction:(id<MTLFunction>)computeFunction completionHandler:(MTLNewComputePipelineStateCompletionHandler)completionHandler NS_SWIFT_NAME(makeComputePipelineState(function:completionHandler:));
- (nullable id<MTLFence>)newFence API_AVAILABLE(ios(10.0)) NS_SWIFT_NAME(makeFence());
- (nullable id<MTLEvent>)newEvent API_AVAILABLE(ios(12.0)) NS_SWIFT_NAME(makeEvent());
- (nullable id<MTLSharedEvent>)newSharedEvent API_AVAILABLE(ios(12.0)) NS_SWIFT_NAME(makeSharedEvent());
- (nullable id<MTLSharedEvent>)newSharedEventWithHandle:(MTLSharedEventHandle *)sharedEventHandle API_AVAILABLE(ios(12.0)) NS_SWIFT_NAME(makeSharedEvent(handle:));
@end
MTL_EXTERN id<MTLDevice> __nullable MTLCreateSystemDefaultDevice(void) API_AVAILABLE(ios(8.0)) NS_RETURNS_RETAINED;
NS_ASSUME_NONNULL_END
