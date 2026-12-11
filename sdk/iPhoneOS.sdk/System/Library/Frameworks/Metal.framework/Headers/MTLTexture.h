/* cerise: MTLTexture. Values from Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
#import <Metal/MTLTypes.h>
#import <Metal/MTLPixelFormat.h>
#import <Metal/MTLResource.h>
#import <IOSurface/IOSurfaceRef.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLBuffer;

typedef NS_ENUM(NSUInteger, MTLTextureType) {
    MTLTextureType1D = 0,
    MTLTextureType1DArray = 1,
    MTLTextureType2D = 2,
    MTLTextureType2DArray = 3,
    MTLTextureType2DMultisample = 4,
    MTLTextureTypeCube = 5,
    MTLTextureTypeCubeArray API_AVAILABLE(ios(11.0)) = 6,
    MTLTextureType3D = 7,
    MTLTextureType2DMultisampleArray API_AVAILABLE(ios(14.0)) = 8,
    MTLTextureTypeTextureBuffer API_AVAILABLE(ios(12.0)) = 9,
} API_AVAILABLE(ios(8.0));

typedef NS_ENUM(uint8_t, MTLTextureSwizzle) {
    MTLTextureSwizzleZero = 0,
    MTLTextureSwizzleOne = 1,
    MTLTextureSwizzleRed = 2,
    MTLTextureSwizzleGreen = 3,
    MTLTextureSwizzleBlue = 4,
    MTLTextureSwizzleAlpha = 5,
} API_AVAILABLE(ios(13.0));

typedef struct {
    MTLTextureSwizzle red, green, blue, alpha;
} MTLTextureSwizzleChannels API_AVAILABLE(ios(13.0));

static inline MTLTextureSwizzleChannels MTLTextureSwizzleChannelsMake(MTLTextureSwizzle r, MTLTextureSwizzle g, MTLTextureSwizzle b, MTLTextureSwizzle a) API_AVAILABLE(ios(13.0)) {
    MTLTextureSwizzleChannels s = {r, g, b, a}; return s;
}
#define MTLTextureSwizzleChannelsDefault (MTLTextureSwizzleChannelsMake(MTLTextureSwizzleRed, MTLTextureSwizzleGreen, MTLTextureSwizzleBlue, MTLTextureSwizzleAlpha))

typedef NS_OPTIONS(NSUInteger, MTLTextureUsage) {
    MTLTextureUsageUnknown = 0x0000,
    MTLTextureUsageShaderRead = 0x0001,
    MTLTextureUsageShaderWrite = 0x0002,
    MTLTextureUsageRenderTarget = 0x0004,
    MTLTextureUsagePixelFormatView = 0x0010,
    MTLTextureUsageShaderAtomic API_AVAILABLE(ios(17.0)) = 0x0020,
} API_AVAILABLE(ios(9.0));

typedef NS_ENUM(NSInteger, MTLTextureCompressionType) {
    MTLTextureCompressionTypeLossless = 0,
    MTLTextureCompressionTypeLossy = 1,
} API_AVAILABLE(ios(15.0));

API_AVAILABLE(ios(8.0))
@protocol MTLTexture <MTLResource>
@property (nullable, readonly) id<MTLResource> rootResource API_DEPRECATED("Use parentTexture or buffer instead", ios(8.0, 10.0));
@property (nullable, readonly) id<MTLTexture> parentTexture API_AVAILABLE(ios(9.0));
@property (readonly) NSUInteger parentRelativeLevel API_AVAILABLE(ios(9.0));
@property (readonly) NSUInteger parentRelativeSlice API_AVAILABLE(ios(9.0));
@property (nullable, readonly) id<MTLBuffer> buffer API_AVAILABLE(ios(9.0));
@property (readonly) NSUInteger bufferOffset API_AVAILABLE(ios(9.0));
@property (readonly) NSUInteger bufferBytesPerRow API_AVAILABLE(ios(9.0));
@property (nullable, readonly) IOSurfaceRef iosurface API_AVAILABLE(ios(11.0));
@property (readonly) NSUInteger iosurfacePlane API_AVAILABLE(ios(11.0));
@property (readonly) MTLTextureType textureType;
@property (readonly) MTLPixelFormat pixelFormat;
@property (readonly) NSUInteger width;
@property (readonly) NSUInteger height;
@property (readonly) NSUInteger depth;
@property (readonly) NSUInteger mipmapLevelCount;
@property (readonly) NSUInteger sampleCount;
@property (readonly) NSUInteger arrayLength;
@property (readonly) MTLTextureUsage usage;
@property (readonly, getter=isShareable) BOOL shareable API_AVAILABLE(ios(13.0));
@property (readonly, getter=isFramebufferOnly) BOOL framebufferOnly;
@property (readonly) NSUInteger firstMipmapInTail API_AVAILABLE(ios(13.0));
@property (readonly) NSUInteger tailSizeInBytes API_AVAILABLE(ios(13.0));
@property (readonly) BOOL isSparse API_AVAILABLE(ios(13.0));
@property (readonly) BOOL allowGPUOptimizedContents API_AVAILABLE(ios(12.0));
@property (readonly) MTLTextureCompressionType compressionType API_AVAILABLE(ios(15.0));
@property (readonly) MTLTextureSwizzleChannels swizzle API_AVAILABLE(ios(13.0));
- (void)getBytes:(void *)pixelBytes bytesPerRow:(NSUInteger)bytesPerRow bytesPerImage:(NSUInteger)bytesPerImage fromRegion:(MTLRegion)region mipmapLevel:(NSUInteger)level slice:(NSUInteger)slice NS_SWIFT_NAME(getBytes(_:bytesPerRow:bytesPerImage:from:mipmapLevel:slice:));
- (void)replaceRegion:(MTLRegion)region mipmapLevel:(NSUInteger)level slice:(NSUInteger)slice withBytes:(const void *)pixelBytes bytesPerRow:(NSUInteger)bytesPerRow bytesPerImage:(NSUInteger)bytesPerImage NS_SWIFT_NAME(replace(region:mipmapLevel:slice:withBytes:bytesPerRow:bytesPerImage:));
- (void)getBytes:(void *)pixelBytes bytesPerRow:(NSUInteger)bytesPerRow fromRegion:(MTLRegion)region mipmapLevel:(NSUInteger)level NS_SWIFT_NAME(getBytes(_:bytesPerRow:from:mipmapLevel:));
- (void)replaceRegion:(MTLRegion)region mipmapLevel:(NSUInteger)level withBytes:(const void *)pixelBytes bytesPerRow:(NSUInteger)bytesPerRow NS_SWIFT_NAME(replace(region:mipmapLevel:withBytes:bytesPerRow:));
- (nullable id<MTLTexture>)newTextureViewWithPixelFormat:(MTLPixelFormat)pixelFormat NS_SWIFT_NAME(makeTextureView(pixelFormat:));
- (nullable id<MTLTexture>)newTextureViewWithPixelFormat:(MTLPixelFormat)pixelFormat textureType:(MTLTextureType)textureType levels:(NSRange)levelRange slices:(NSRange)sliceRange API_AVAILABLE(ios(9.0)) NS_SWIFT_NAME(makeTextureView(pixelFormat:textureType:levels:slices:));
- (nullable id<MTLTexture>)newTextureViewWithPixelFormat:(MTLPixelFormat)pixelFormat textureType:(MTLTextureType)textureType levels:(NSRange)levelRange slices:(NSRange)sliceRange swizzle:(MTLTextureSwizzleChannels)swizzle API_AVAILABLE(ios(13.0)) NS_SWIFT_NAME(makeTextureView(pixelFormat:textureType:levels:slices:swizzle:));
@end
NS_ASSUME_NONNULL_END
