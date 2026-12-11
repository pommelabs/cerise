/* cerise: Metal's value types: origins, sizes, regions, clear colours,
   viewports and scissor rectangles. Written from Apple's Metal
   documentation (developer.apple.com/documentation/metal). */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef struct { NSUInteger x, y, z; } MTLOrigin;
typedef struct { NSUInteger width, height, depth; } MTLSize;
typedef struct { MTLOrigin origin; MTLSize size; } MTLRegion;
typedef struct { NSUInteger location, length; } MTLRange;
typedef struct { double red, green, blue, alpha; } MTLClearColor;
typedef struct { double originX, originY, width, height, znear, zfar; } MTLViewport;
typedef struct { NSUInteger x, y, width, height; } MTLScissorRect;
typedef struct { uint32_t x, y; } MTLSamplePosition;
typedef uint64_t MTLGPUAddress;

static inline MTLOrigin MTLOriginMake(NSUInteger x, NSUInteger y, NSUInteger z) {
    MTLOrigin o = {x, y, z}; return o;
}
static inline MTLSize MTLSizeMake(NSUInteger width, NSUInteger height, NSUInteger depth) {
    MTLSize s = {width, height, depth}; return s;
}
static inline MTLRegion MTLRegionMake1D(NSUInteger x, NSUInteger width) {
    MTLRegion r = {{x, 0, 0}, {width, 1, 1}}; return r;
}
static inline MTLRegion MTLRegionMake2D(NSUInteger x, NSUInteger y, NSUInteger width, NSUInteger height) {
    MTLRegion r = {{x, y, 0}, {width, height, 1}}; return r;
}
static inline MTLRegion MTLRegionMake3D(NSUInteger x, NSUInteger y, NSUInteger z, NSUInteger width, NSUInteger height, NSUInteger depth) {
    MTLRegion r = {{x, y, z}, {width, height, depth}}; return r;
}
static inline MTLRange MTLRangeMake(NSUInteger location, NSUInteger length) {
    MTLRange r = {location, length}; return r;
}
static inline MTLClearColor MTLClearColorMake(double red, double green, double blue, double alpha) {
    MTLClearColor c = {red, green, blue, alpha}; return c;
}
NS_ASSUME_NONNULL_END
