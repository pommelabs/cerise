/* cerise: Metal's descriptor and helper classes. A subset of each
   class's properties. Written from Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
#import <Metal/MTLPixelFormat.h>
#import <Metal/MTLResource.h>
#import <Metal/MTLTexture.h>
#import <Metal/MTLSampler.h>
#import <Metal/MTLDepthStencil.h>
#import <Metal/MTLLibrary.h>
#import <Metal/MTLRenderPipeline.h>
#import <Metal/MTLRenderPass.h>
#import <Metal/MTLRenderCommandEncoder.h>
#import <Metal/MTLCommandQueue.h>
#import <Metal/MTLVertexDescriptor.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLBuffer;
@class MTLStencilDescriptor, MTLStageInputOutputDescriptor;
MTL_EXPORT API_AVAILABLE(ios(11.0))
@interface MTLArgumentDescriptor : NSObject <NSCopying>
@property (nonatomic) NSUInteger index;
@property (nonatomic) NSUInteger arrayLength;
+ (MTLArgumentDescriptor *)argumentDescriptor;
@end
MTL_EXPORT API_AVAILABLE(ios(14.0))
@interface MTLBlitPassDescriptor : NSObject <NSCopying>
+ (MTLBlitPassDescriptor *)blitPassDescriptor;
@end
MTL_EXPORT API_AVAILABLE(ios(13.0))
@interface MTLCaptureDescriptor : NSObject <NSCopying>
@property (nonatomic, strong, nullable) id captureObject;
@property (nonatomic, copy, nullable) NSURL *outputURL;
@end
MTL_EXPORT API_AVAILABLE(ios(14.0))
@interface MTLCommandBufferDescriptor : NSObject <NSCopying>
@property (readwrite, nonatomic) BOOL retainedReferences;
@property (readwrite, nonatomic) MTLCommandBufferErrorOption errorOptions;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLCompileOptions : NSObject <NSCopying>
@property (nullable, readwrite, copy, nonatomic) NSDictionary<NSString *, NSObject *> *preprocessorMacros;
@property (readwrite, nonatomic) BOOL preserveInvariance API_AVAILABLE(ios(14.0));
@property (readwrite, nonatomic) BOOL fastMathEnabled API_DEPRECATED("Use mathMode instead", ios(8.0, 18.0));
@property (readwrite, nonatomic) MTLLanguageVersion languageVersion API_AVAILABLE(ios(9.0));
@property (readwrite, nonatomic) MTLLibraryType libraryType API_AVAILABLE(ios(14.0));
@property (readwrite, nullable, nonatomic) NSString *installName API_AVAILABLE(ios(14.0));
@end
MTL_EXPORT API_AVAILABLE(ios(9.0))
@interface MTLComputePipelineDescriptor : NSObject <NSCopying>
@property (nullable, copy, nonatomic) NSString *label;
@property (readwrite, nonatomic) BOOL threadGroupSizeIsMultipleOfThreadExecutionWidth;
@property (readwrite, nonatomic) NSUInteger maxTotalThreadsPerThreadgroup API_AVAILABLE(ios(12.0));
@property (nullable, readwrite, nonatomic, strong) id<MTLFunction> computeFunction;
@property (nullable, copy, nonatomic) MTLStageInputOutputDescriptor *stageInputDescriptor API_AVAILABLE(ios(10.0));
@property (readonly) MTLPipelineBufferDescriptorArray *buffers API_AVAILABLE(ios(11.0));
- (void)reset;
@end
MTL_EXPORT API_AVAILABLE(ios(14.0))
@interface MTLCounterSampleBufferDescriptor : NSObject <NSCopying>
@property (copy, nonatomic) NSString *label;
@property (readwrite, nonatomic) NSUInteger sampleCount;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLDepthStencilDescriptor : NSObject <NSCopying>
@property (nonatomic, getter=isDepthWriteEnabled) BOOL depthWriteEnabled;
@property (nonatomic) MTLCompareFunction depthCompareFunction;
@property (copy, nonatomic, null_resettable) MTLStencilDescriptor *frontFaceStencil;
@property (copy, nonatomic, null_resettable) MTLStencilDescriptor *backFaceStencil;
@property (nullable, copy, nonatomic) NSString *label;
@end
MTL_EXPORT API_AVAILABLE(ios(10.0))
@interface MTLFunctionConstantValues : NSObject <NSCopying>
- (void)setConstantValue:(const void *)value type:(NSUInteger)type atIndex:(NSUInteger)index NS_SWIFT_NAME(setConstantValue(_:type:index:));
- (void)setConstantValue:(const void *)value type:(NSUInteger)type withName:(NSString *)name;
- (void)reset;
@end
MTL_EXPORT API_AVAILABLE(ios(10.0))
@interface MTLHeapDescriptor : NSObject <NSCopying>
@property (readwrite, nonatomic) NSUInteger size;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassDescriptor : NSObject <NSCopying>
+ (MTLRenderPassDescriptor *)renderPassDescriptor;
@property (nonatomic) NSUInteger renderTargetWidth API_AVAILABLE(ios(11.0));
@property (nonatomic) NSUInteger renderTargetHeight API_AVAILABLE(ios(11.0));
@property (nonatomic) NSUInteger renderTargetArrayLength API_AVAILABLE(ios(12.0));
@property (nonatomic) NSUInteger defaultRasterSampleCount API_AVAILABLE(ios(11.0));
@property (readonly) MTLRenderPassColorAttachmentDescriptorArray *colorAttachments;
@property (copy, nonatomic, null_resettable) MTLRenderPassDepthAttachmentDescriptor *depthAttachment;
@property (copy, nonatomic, null_resettable) MTLRenderPassStencilAttachmentDescriptor *stencilAttachment;
@property (nullable, nonatomic, strong) id<MTLBuffer> visibilityResultBuffer;
@property (nonatomic) NSUInteger tileWidth API_AVAILABLE(ios(11.0));
@property (nonatomic) NSUInteger tileHeight API_AVAILABLE(ios(11.0));
@property (nonatomic) NSUInteger imageblockSampleLength API_AVAILABLE(ios(11.0));
@property (nonatomic) NSUInteger threadgroupMemoryLength API_AVAILABLE(ios(11.0));
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPipelineDescriptor : NSObject <NSCopying>
@property (nullable, copy, nonatomic) NSString *label;
@property (readwrite, nonatomic) NSUInteger rasterSampleCount;
@property (readwrite, nonatomic, getter=isAlphaToCoverageEnabled) BOOL alphaToCoverageEnabled;
@property (readwrite, nonatomic, getter=isRasterizationEnabled) BOOL rasterizationEnabled;
@property (nonatomic) MTLPixelFormat depthAttachmentPixelFormat;
@property (nonatomic) MTLPixelFormat stencilAttachmentPixelFormat;
@property (nullable, readwrite, nonatomic, strong) id<MTLFunction> vertexFunction;
@property (nullable, readwrite, nonatomic, strong) id<MTLFunction> fragmentFunction;
@property (nullable, copy, nonatomic) MTLVertexDescriptor *vertexDescriptor;
@property (readonly) MTLRenderPipelineColorAttachmentDescriptorArray *colorAttachments;
@property (readonly) MTLPipelineBufferDescriptorArray *vertexBuffers API_AVAILABLE(ios(11.0));
@property (readonly) MTLPipelineBufferDescriptorArray *fragmentBuffers API_AVAILABLE(ios(11.0));
@property (readwrite, nonatomic, getter=isAlphaToOneEnabled) BOOL alphaToOneEnabled;
@property (readwrite, nonatomic) MTLPrimitiveTopologyClass inputPrimitiveTopology API_AVAILABLE(ios(12.0));
@property (readwrite, nonatomic) NSUInteger maxVertexAmplificationCount API_AVAILABLE(ios(13.0));
@property (readwrite, nonatomic) BOOL supportIndirectCommandBuffers API_AVAILABLE(ios(12.0));
- (void)reset;
@end
MTL_EXPORT API_AVAILABLE(ios(18.0))
@interface MTLResidencySetDescriptor : NSObject <NSCopying>
@property (copy, nullable, atomic) NSString *label;
@property (readwrite, nonatomic) NSUInteger initialCapacity;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLSamplerDescriptor : NSObject <NSCopying>
@property (nonatomic) MTLSamplerMinMagFilter minFilter;
@property (nonatomic) MTLSamplerMinMagFilter magFilter;
@property (nonatomic) MTLSamplerMipFilter mipFilter;
@property (nonatomic) MTLSamplerAddressMode sAddressMode;
@property (nonatomic) MTLSamplerAddressMode tAddressMode;
@property (nonatomic) MTLSamplerAddressMode rAddressMode;
@property (nonatomic) MTLSamplerBorderColor borderColor API_AVAILABLE(ios(14.0));
@property (nonatomic) BOOL normalizedCoordinates;
@property (nonatomic) BOOL lodAverage API_AVAILABLE(ios(9.0));
@property (nonatomic) MTLCompareFunction compareFunction API_AVAILABLE(ios(9.0));
@property (nonatomic) NSUInteger maxAnisotropy;
@property (nonatomic) float lodMinClamp;
@property (nonatomic) float lodMaxClamp;
@property (nonatomic) BOOL supportArgumentBuffers API_AVAILABLE(ios(11.0));
@property (nullable, copy, nonatomic) NSString *label;
@end
MTL_EXPORT API_AVAILABLE(ios(12.0))
@interface MTLSharedEventListener : NSObject
- (instancetype)init;
- (instancetype)initWithDispatchQueue:(dispatch_queue_t)dispatchQueue;
@property (nonnull, readonly) dispatch_queue_t dispatchQueue;
@end
MTL_EXPORT API_AVAILABLE(ios(10.0))
@interface MTLStageInputOutputDescriptor : NSObject <NSCopying>
+ (MTLStageInputOutputDescriptor *)stageInputOutputDescriptor;
@property (assign, nonatomic) NSUInteger indexBufferIndex;
- (void)reset;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLStencilDescriptor : NSObject <NSCopying>
@property (nonatomic) uint32_t readMask;
@property (nonatomic) uint32_t writeMask;
@property (nonatomic) MTLCompareFunction stencilCompareFunction;
@property (nonatomic) MTLStencilOperation stencilFailureOperation;
@property (nonatomic) MTLStencilOperation depthFailureOperation;
@property (nonatomic) MTLStencilOperation depthStencilPassOperation;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLTextureDescriptor : NSObject <NSCopying>
+ (MTLTextureDescriptor *)texture2DDescriptorWithPixelFormat:(MTLPixelFormat)pixelFormat width:(NSUInteger)width height:(NSUInteger)height mipmapped:(BOOL)mipmapped NS_SWIFT_NAME(texture2DDescriptor(pixelFormat:width:height:mipmapped:));
+ (MTLTextureDescriptor *)textureCubeDescriptorWithPixelFormat:(MTLPixelFormat)pixelFormat size:(NSUInteger)size mipmapped:(BOOL)mipmapped NS_SWIFT_NAME(textureCubeDescriptor(pixelFormat:size:mipmapped:));
+ (MTLTextureDescriptor *)textureBufferDescriptorWithPixelFormat:(MTLPixelFormat)pixelFormat width:(NSUInteger)width resourceOptions:(MTLResourceOptions)resourceOptions usage:(MTLTextureUsage)usage API_AVAILABLE(ios(12.0)) NS_SWIFT_NAME(textureBufferDescriptor(with:width:resourceOptions:usage:));
@property (readwrite, nonatomic) MTLPixelFormat pixelFormat;
@property (readwrite, nonatomic) NSUInteger width;
@property (readwrite, nonatomic) NSUInteger height;
@property (readwrite, nonatomic) NSUInteger depth;
@property (readwrite, nonatomic) NSUInteger mipmapLevelCount;
@property (readwrite, nonatomic) NSUInteger sampleCount;
@property (readwrite, nonatomic) NSUInteger arrayLength;
@property (readwrite, nonatomic) MTLTextureType textureType;
@property (readwrite, nonatomic) MTLResourceOptions resourceOptions;
@property (readwrite, nonatomic) MTLCPUCacheMode cpuCacheMode API_AVAILABLE(ios(9.0));
@property (readwrite, nonatomic) MTLStorageMode storageMode API_AVAILABLE(ios(9.0));
@property (readwrite, nonatomic) MTLHazardTrackingMode hazardTrackingMode API_AVAILABLE(ios(13.0));
@property (readwrite, nonatomic) MTLTextureUsage usage API_AVAILABLE(ios(9.0));
@property (readwrite, nonatomic) BOOL allowGPUOptimizedContents API_AVAILABLE(ios(12.0));
@property (readwrite, nonatomic) MTLTextureCompressionType compressionType API_AVAILABLE(ios(15.0));
@property (readwrite, nonatomic) MTLTextureSwizzleChannels swizzle API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
