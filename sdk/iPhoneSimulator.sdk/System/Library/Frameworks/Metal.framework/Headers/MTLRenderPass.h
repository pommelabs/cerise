/* cerise: render pass attachment descriptors. Values from Apple's Metal
   documentation. */
#import <Metal/MTLDefines.h>
#import <Metal/MTLTypes.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLTexture;
typedef NS_ENUM(NSUInteger, MTLLoadAction) {
    MTLLoadActionDontCare = 0,
    MTLLoadActionLoad = 1,
    MTLLoadActionClear = 2,
} API_AVAILABLE(ios(8.0));
typedef NS_ENUM(NSUInteger, MTLStoreAction) {
    MTLStoreActionDontCare = 0,
    MTLStoreActionStore = 1,
    MTLStoreActionMultisampleResolve = 2,
    MTLStoreActionStoreAndMultisampleResolve API_AVAILABLE(ios(10.0)) = 3,
    MTLStoreActionUnknown API_AVAILABLE(ios(10.0)) = 4,
    MTLStoreActionCustomSampleDepthStore API_AVAILABLE(ios(11.0)) = 5,
} API_AVAILABLE(ios(8.0));
typedef NS_OPTIONS(NSUInteger, MTLStoreActionOptions) {
    MTLStoreActionOptionNone = 0,
    MTLStoreActionOptionCustomSamplePositions = 1 << 0,
} API_AVAILABLE(ios(11.0));
typedef NS_ENUM(NSUInteger, MTLMultisampleDepthResolveFilter) {
    MTLMultisampleDepthResolveFilterSample0 = 0,
    MTLMultisampleDepthResolveFilterMin = 1,
    MTLMultisampleDepthResolveFilterMax = 2,
} API_AVAILABLE(ios(9.0));
typedef NS_ENUM(NSUInteger, MTLMultisampleStencilResolveFilter) {
    MTLMultisampleStencilResolveFilterSample0 = 0,
    MTLMultisampleStencilResolveFilterDepthResolvedSample = 1,
} API_AVAILABLE(ios(12.0));

MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassAttachmentDescriptor : NSObject <NSCopying>
@property (nullable, nonatomic, strong) id<MTLTexture> texture;
@property (nonatomic) NSUInteger level;
@property (nonatomic) NSUInteger slice;
@property (nonatomic) NSUInteger depthPlane;
@property (nullable, nonatomic, strong) id<MTLTexture> resolveTexture;
@property (nonatomic) NSUInteger resolveLevel;
@property (nonatomic) NSUInteger resolveSlice;
@property (nonatomic) NSUInteger resolveDepthPlane;
@property (nonatomic) MTLLoadAction loadAction;
@property (nonatomic) MTLStoreAction storeAction;
@property (nonatomic) MTLStoreActionOptions storeActionOptions API_AVAILABLE(ios(11.0));
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassColorAttachmentDescriptor : MTLRenderPassAttachmentDescriptor
@property (nonatomic) MTLClearColor clearColor;
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassDepthAttachmentDescriptor : MTLRenderPassAttachmentDescriptor
@property (nonatomic) double clearDepth;
@property (nonatomic) MTLMultisampleDepthResolveFilter depthResolveFilter API_AVAILABLE(ios(9.0));
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassStencilAttachmentDescriptor : MTLRenderPassAttachmentDescriptor
@property (nonatomic) uint32_t clearStencil;
@property (nonatomic) MTLMultisampleStencilResolveFilter stencilResolveFilter API_AVAILABLE(ios(12.0));
@end
MTL_EXPORT API_AVAILABLE(ios(8.0))
@interface MTLRenderPassColorAttachmentDescriptorArray : NSObject
- (MTLRenderPassColorAttachmentDescriptor *)objectAtIndexedSubscript:(NSUInteger)attachmentIndex;
- (void)setObject:(nullable MTLRenderPassColorAttachmentDescriptor *)attachment atIndexedSubscript:(NSUInteger)attachmentIndex;
@end
NS_ASSUME_NONNULL_END
