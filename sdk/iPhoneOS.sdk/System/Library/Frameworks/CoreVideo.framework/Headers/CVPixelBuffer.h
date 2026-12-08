/* cerise: CVPixelBuffer, an image buffer in main memory. */
#ifndef CVPIXELBUFFER_H
#define CVPIXELBUFFER_H
#include <CoreVideo/CVImageBuffer.h>
CF_ASSUME_NONNULL_BEGIN
CF_IMPLICIT_BRIDGING_ENABLED

/* Pixel formats are four-character codes. */
enum {
  kCVPixelFormatType_32ARGB = 0x00000020,
  kCVPixelFormatType_32BGRA = 'BGRA',
  kCVPixelFormatType_32RGBA = 'RGBA',
  kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange = '420v',
  kCVPixelFormatType_420YpCbCr8BiPlanarFullRange = '420f',
};

typedef CF_OPTIONS(CVOptionFlags, CVPixelBufferLockFlags) {
  kCVPixelBufferLock_ReadOnly = 0x00000001,
};

typedef CVImageBufferRef CVPixelBufferRef;

CV_EXPORT CFTypeID CVPixelBufferGetTypeID(void) API_AVAILABLE(ios(4.0));
CV_EXPORT CVPixelBufferRef _Nullable CVPixelBufferRetain(CVPixelBufferRef _Nullable texture) API_AVAILABLE(ios(4.0));
CV_EXPORT void CVPixelBufferRelease(CV_RELEASES_ARGUMENT CVPixelBufferRef _Nullable texture) API_AVAILABLE(ios(4.0));
CV_EXPORT CVReturn CVPixelBufferCreate(CFAllocatorRef _Nullable allocator, size_t width,
                                       size_t height, OSType pixelFormatType,
                                       CFDictionaryRef _Nullable pixelBufferAttributes,
                                       CV_RETURNS_RETAINED_PARAMETER CVPixelBufferRef _Nullable *_Nonnull pixelBufferOut) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetWidth(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetHeight(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT OSType CVPixelBufferGetPixelFormatType(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetBytesPerRow(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetDataSize(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT Boolean CVPixelBufferIsPlanar(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetPlaneCount(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetWidthOfPlane(CVPixelBufferRef pixelBuffer, size_t planeIndex) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetHeightOfPlane(CVPixelBufferRef pixelBuffer, size_t planeIndex) API_AVAILABLE(ios(4.0));
CV_EXPORT size_t CVPixelBufferGetBytesPerRowOfPlane(CVPixelBufferRef pixelBuffer, size_t planeIndex) API_AVAILABLE(ios(4.0));
CV_EXPORT void *_Nullable CVPixelBufferGetBaseAddress(CVPixelBufferRef pixelBuffer) API_AVAILABLE(ios(4.0));
CV_EXPORT void *_Nullable CVPixelBufferGetBaseAddressOfPlane(CVPixelBufferRef pixelBuffer, size_t planeIndex) API_AVAILABLE(ios(4.0));
CV_EXPORT CVReturn CVPixelBufferLockBaseAddress(CVPixelBufferRef pixelBuffer, CVPixelBufferLockFlags lockFlags) API_AVAILABLE(ios(4.0));
CV_EXPORT CVReturn CVPixelBufferUnlockBaseAddress(CVPixelBufferRef pixelBuffer, CVPixelBufferLockFlags unlockFlags) API_AVAILABLE(ios(4.0));

CF_IMPLICIT_BRIDGING_DISABLED
CF_ASSUME_NONNULL_END
#endif
