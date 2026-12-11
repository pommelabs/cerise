/* cerise: MTLBuffer. From Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
#import <Metal/MTLResource.h>
#import <Metal/MTLPixelFormat.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLTexture;
@class MTLTextureDescriptor;
API_AVAILABLE(ios(8.0))
@protocol MTLBuffer <MTLResource>
@property (readonly) NSUInteger length;
- (void *)contents NS_RETURNS_INNER_POINTER;
- (void)didModifyRange:(NSRange)range API_UNAVAILABLE(ios);
- (nullable id<MTLTexture>)newTextureWithDescriptor:(MTLTextureDescriptor *)descriptor offset:(NSUInteger)offset bytesPerRow:(NSUInteger)bytesPerRow API_AVAILABLE(ios(8.0)) NS_SWIFT_NAME(makeTexture(descriptor:offset:bytesPerRow:));
- (void)addDebugMarker:(NSString *)marker range:(NSRange)range API_AVAILABLE(ios(11.0));
- (void)removeAllDebugMarkers API_AVAILABLE(ios(11.0));
@property (readonly) uint64_t gpuAddress API_AVAILABLE(ios(16.0));
@end
NS_ASSUME_NONNULL_END
