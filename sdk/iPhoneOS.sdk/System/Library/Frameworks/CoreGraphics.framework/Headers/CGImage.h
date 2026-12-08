/* cerise: CGImage. */
#ifndef __CERISE_CGIMAGE__
#define __CERISE_CGIMAGE__
#include <CoreGraphics/CGBase.h>
#include <CoreGraphics/CGColorSpace.h>
#include <CoreGraphics/CGDataProvider.h>
#include <CoreGraphics/CGGeometry.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGImage *CGImageRef;
typedef CF_ENUM(unsigned int, CGImageAlphaInfo) {
    kCGImageAlphaNone = 0,
    kCGImageAlphaPremultipliedLast = 1,
    kCGImageAlphaPremultipliedFirst = 2,
    kCGImageAlphaLast = 3,
    kCGImageAlphaFirst = 4,
    kCGImageAlphaNoneSkipLast = 5,
    kCGImageAlphaNoneSkipFirst = 6,
    kCGImageAlphaOnly = 7,
};
typedef CF_OPTIONS(unsigned int, CGBitmapInfo) {
    kCGBitmapAlphaInfoMask = 31,
    kCGBitmapFloatInfoMask = 3840,
    kCGBitmapFloatComponents = 0x100,
    kCGBitmapByteOrderMask = 28672,
    kCGBitmapByteOrderDefault = 0,
    kCGBitmapByteOrder16Little = 0x1000,
    kCGBitmapByteOrder32Little = 0x2000,
    kCGBitmapByteOrder16Big = 12288,
    kCGBitmapByteOrder32Big = 0x4000,
};
#define kCGBitmapByteOrder16Host 0x1000U
#define kCGBitmapByteOrder32Host 0x2000U
/* The byte-order and pixel-format fields of a CGBitmapInfo, as their own
   types. */
typedef CF_ENUM(uint32_t, CGImageByteOrderInfo) {
    kCGImageByteOrderMask = 0x7000,
    kCGImageByteOrderDefault = (0 << 12),
    kCGImageByteOrder16Little = (1 << 12),
    kCGImageByteOrder32Little = (2 << 12),
    kCGImageByteOrder16Big = (3 << 12),
    kCGImageByteOrder32Big = (4 << 12),
};
typedef CF_ENUM(uint32_t, CGImagePixelFormatInfo) {
    kCGImagePixelFormatMask = 0xF0000,
    kCGImagePixelFormatPacked = (0 << 16),
    kCGImagePixelFormatRGB555 = (1 << 16),
    kCGImagePixelFormatRGB565 = (2 << 16),
    kCGImagePixelFormatRGB101010 = (3 << 16),
    kCGImagePixelFormatRGBCIF10 = (4 << 16),
};
CG_EXTERN CFTypeID CGImageGetTypeID(void);
CG_EXTERN CGImageRef _Nullable CGImageMaskCreate(size_t width, size_t height, size_t bitsPerComponent, size_t bitsPerPixel, size_t bytesPerRow, CGDataProviderRef _Nullable provider, const CGFloat * _Nullable decode, bool shouldInterpolate);
CG_EXTERN CGImageRef _Nullable CGImageCreate(size_t width, size_t height, size_t bitsPerComponent, size_t bitsPerPixel, size_t bytesPerRow, CGColorSpaceRef _Nullable space, CGBitmapInfo bitmapInfo, CGDataProviderRef _Nullable provider, const CGFloat * _Nullable decode, bool shouldInterpolate, CGColorRenderingIntent intent);
CG_EXTERN CGImageRef _Nullable CGImageCreateWithJPEGDataProvider(CGDataProviderRef _Nullable source, const CGFloat * _Nullable decode, bool shouldInterpolate, CGColorRenderingIntent intent);
CG_EXTERN CGImageRef _Nullable CGImageCreateWithPNGDataProvider(CGDataProviderRef _Nullable source, const CGFloat * _Nullable decode, bool shouldInterpolate, CGColorRenderingIntent intent);
CG_EXTERN CGImageRef _Nullable CGImageCreateWithImageInRect(CGImageRef _Nullable image, CGRect rect);
CG_EXTERN CGImageRef _Nullable CGImageCreateWithMask(CGImageRef _Nullable image, CGImageRef _Nullable mask);
CG_EXTERN CGImageRef _Nullable CGImageCreateCopy(CGImageRef _Nullable image);
CG_EXTERN CGImageRef _Nullable CGImageCreateCopyWithColorSpace(CGImageRef _Nullable image, CGColorSpaceRef _Nullable space);
CG_EXTERN CGImageRef _Nullable CGImageRetain(CGImageRef _Nullable image);
CG_EXTERN void CGImageRelease(CGImageRef _Nullable image);
CG_EXTERN bool CGImageIsMask(CGImageRef _Nullable image);
CG_EXTERN size_t CGImageGetWidth(CGImageRef _Nullable image);
CG_EXTERN size_t CGImageGetHeight(CGImageRef _Nullable image);
CG_EXTERN size_t CGImageGetBitsPerComponent(CGImageRef _Nullable image);
CG_EXTERN size_t CGImageGetBitsPerPixel(CGImageRef _Nullable image);
CG_EXTERN size_t CGImageGetBytesPerRow(CGImageRef _Nullable image);
CG_EXTERN CGColorSpaceRef _Nullable CGImageGetColorSpace(CGImageRef _Nullable image);
CG_EXTERN CGImageAlphaInfo CGImageGetAlphaInfo(CGImageRef _Nullable image);
CG_EXTERN CGDataProviderRef _Nullable CGImageGetDataProvider(CGImageRef _Nullable image);
CG_EXTERN const CGFloat * _Nullable CGImageGetDecode(CGImageRef _Nullable image);
CG_EXTERN bool CGImageGetShouldInterpolate(CGImageRef _Nullable image);
CG_EXTERN CGColorRenderingIntent CGImageGetRenderingIntent(CGImageRef _Nullable image);
CG_EXTERN CGBitmapInfo CGImageGetBitmapInfo(CGImageRef _Nullable image);
CG_EXTERN CFStringRef _Nullable CGImageGetUTType(CGImageRef _Nullable image) API_AVAILABLE(ios(9.0));
CG_EXTERN CGImageByteOrderInfo CGImageGetByteOrderInfo(CGImageRef _Nullable image) API_AVAILABLE(ios(12.0));
CG_EXTERN CGImagePixelFormatInfo CGImageGetPixelFormatInfo(CGImageRef _Nullable image) API_AVAILABLE(ios(12.0));
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
