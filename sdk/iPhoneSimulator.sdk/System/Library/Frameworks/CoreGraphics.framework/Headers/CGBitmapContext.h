/* cerise: CGBitmapContext. */
#ifndef __CERISE_CGBITMAPCONTEXT__
#define __CERISE_CGBITMAPCONTEXT__
#include <CoreGraphics/CGContext.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef void (*CGBitmapContextReleaseDataCallback)(void * _Nullable releaseInfo, void * _Nullable data);
CG_EXTERN CGContextRef _Nullable CGBitmapContextCreateWithData(void * _Nullable data, size_t width, size_t height, size_t bitsPerComponent, size_t bytesPerRow, CGColorSpaceRef _Nullable space, uint32_t bitmapInfo, CGBitmapContextReleaseDataCallback _Nullable releaseCallback, void * _Nullable releaseInfo) API_AVAILABLE(ios(4.0));
CG_EXTERN CGContextRef _Nullable CGBitmapContextCreate(void * _Nullable data, size_t width, size_t height, size_t bitsPerComponent, size_t bytesPerRow, CGColorSpaceRef _Nullable space, uint32_t bitmapInfo);
CG_EXTERN void * _Nullable CGBitmapContextGetData(CGContextRef _Nullable context);
CG_EXTERN size_t CGBitmapContextGetWidth(CGContextRef _Nullable context);
CG_EXTERN size_t CGBitmapContextGetHeight(CGContextRef _Nullable context);
CG_EXTERN size_t CGBitmapContextGetBitsPerComponent(CGContextRef _Nullable context);
CG_EXTERN size_t CGBitmapContextGetBitsPerPixel(CGContextRef _Nullable context);
CG_EXTERN size_t CGBitmapContextGetBytesPerRow(CGContextRef _Nullable context);
CG_EXTERN CGColorSpaceRef _Nullable CGBitmapContextGetColorSpace(CGContextRef _Nullable context);
CG_EXTERN CGImageAlphaInfo CGBitmapContextGetAlphaInfo(CGContextRef _Nullable context);
CG_EXTERN CGBitmapInfo CGBitmapContextGetBitmapInfo(CGContextRef _Nullable context);
CG_EXTERN CGImageRef _Nullable CGBitmapContextCreateImage(CGContextRef _Nullable context);
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
