/* cerise: Metal's descriptor and helper classes. A subset of each
   class's properties. Written from Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
#import <Metal/MTLPixelFormat.h>
NS_ASSUME_NONNULL_BEGIN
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
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLCompileOptions : NSObject <NSCopying>
@property (nullable, readwrite, copy, nonatomic) NSDictionary<NSString *, NSObject *> *preprocessorMacros;
@property (readwrite, nonatomic) BOOL preserveInvariance;
@end
MTL_EXPORT API_AVAILABLE(ios(9.0))
@interface MTLComputePipelineDescriptor : NSObject <NSCopying>
@property (nullable, copy, nonatomic) NSString *label;
@property (readwrite, nonatomic) BOOL threadGroupSizeIsMultipleOfThreadExecutionWidth;
@property (readwrite, nonatomic) NSUInteger maxTotalThreadsPerThreadgroup;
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
@property (nullable, copy, nonatomic) NSString *label;
@end
MTL_EXPORT API_AVAILABLE(ios(10.0))
@interface MTLFunctionConstantValues : NSObject <NSCopying>
- (void)setConstantValue:(const void *)value type:(NSUInteger)type atIndex:(NSUInteger)index;
- (void)setConstantValue:(const void *)value type:(NSUInteger)type withName:(NSString *)name;
- (void)reset;
@end
MTL_EXPORT API_AVAILABLE(ios(10.0))
@interface MTLHeapDescriptor : NSObject <NSCopying>
@property (readwrite, nonatomic) NSUInteger size;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassAttachmentDescriptor : NSObject <NSCopying>
@property (nonatomic) NSUInteger level;
@property (nonatomic) NSUInteger slice;
@property (nonatomic) NSUInteger depthPlane;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassDepthAttachmentDescriptor : MTLRenderPassAttachmentDescriptor
@property (nonatomic) double clearDepth;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassStencilAttachmentDescriptor : MTLRenderPassAttachmentDescriptor
@property (nonatomic) uint32_t clearStencil;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassDescriptor : NSObject <NSCopying>
+ (MTLRenderPassDescriptor *)renderPassDescriptor;
@property (copy, nonatomic, null_resettable) MTLRenderPassDepthAttachmentDescriptor *depthAttachment;
@property (copy, nonatomic, null_resettable) MTLRenderPassStencilAttachmentDescriptor *stencilAttachment;
@property (nonatomic) NSUInteger renderTargetWidth;
@property (nonatomic) NSUInteger renderTargetHeight;
@property (nonatomic) NSUInteger renderTargetArrayLength;
@property (nonatomic) NSUInteger defaultRasterSampleCount;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPipelineDescriptor : NSObject <NSCopying>
@property (nullable, copy, nonatomic) NSString *label;
@property (readwrite, nonatomic) NSUInteger rasterSampleCount;
@property (readwrite, nonatomic, getter=isAlphaToCoverageEnabled) BOOL alphaToCoverageEnabled;
@property (readwrite, nonatomic, getter=isRasterizationEnabled) BOOL rasterizationEnabled;
@property (nonatomic) MTLPixelFormat depthAttachmentPixelFormat;
@property (nonatomic) MTLPixelFormat stencilAttachmentPixelFormat;
- (void)reset;
@end
MTL_EXPORT API_AVAILABLE(ios(18.0))
@interface MTLResidencySetDescriptor : NSObject <NSCopying>
@property (copy, nullable, atomic) NSString *label;
@property (readwrite, nonatomic) NSUInteger initialCapacity;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLSamplerDescriptor : NSObject <NSCopying>
@property (nonatomic) NSUInteger maxAnisotropy;
@property (nonatomic) float lodMinClamp;
@property (nonatomic) float lodMaxClamp;
@property (nonatomic) BOOL supportArgumentBuffers;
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
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLTextureDescriptor : NSObject <NSCopying>
+ (MTLTextureDescriptor *)texture2DDescriptorWithPixelFormat:(MTLPixelFormat)pixelFormat width:(NSUInteger)width height:(NSUInteger)height mipmapped:(BOOL)mipmapped;
@property (readwrite, nonatomic) MTLPixelFormat pixelFormat;
@property (readwrite, nonatomic) NSUInteger width;
@property (readwrite, nonatomic) NSUInteger height;
@property (readwrite, nonatomic) NSUInteger depth;
@property (readwrite, nonatomic) NSUInteger mipmapLevelCount;
@property (readwrite, nonatomic) NSUInteger sampleCount;
@property (readwrite, nonatomic) NSUInteger arrayLength;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLVertexDescriptor : NSObject <NSCopying>
+ (MTLVertexDescriptor *)vertexDescriptor;
- (void)reset;
@end
NS_ASSUME_NONNULL_END
