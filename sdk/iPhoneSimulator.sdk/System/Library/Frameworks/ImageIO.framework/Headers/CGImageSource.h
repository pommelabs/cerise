/* cerise: CGImageSource, which reads images, thumbnails and properties
   from data, a URL or a data provider. */
#ifndef CGIMAGESOURCE_H_
#define CGIMAGESOURCE_H_
#include <ImageIO/ImageIOBase.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
typedef struct CF_BRIDGED_TYPE(id) CGImageSource *CGImageSourceRef;
typedef CF_ENUM(int32_t, CGImageSourceStatus) {
    kCGImageStatusUnexpectedEOF = -5,
    kCGImageStatusInvalidData = -4,
    kCGImageStatusUnknownType = -3,
    kCGImageStatusReadingHeader = -2,
    kCGImageStatusIncomplete = -1,
    kCGImageStatusComplete = 0,
};
IMAGEIO_EXTERN const CFStringRef kCGImageSourceTypeIdentifierHint API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceShouldCache API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceShouldCacheImmediately API_AVAILABLE(ios(7.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceShouldAllowFloat API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceCreateThumbnailFromImageIfAbsent API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceCreateThumbnailFromImageAlways API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceThumbnailMaxPixelSize API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceCreateThumbnailWithTransform API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceSubsampleFactor API_AVAILABLE(ios(9.0));
CFTypeID CGImageSourceGetTypeID(void) API_AVAILABLE(ios(4.0));
CFArrayRef CGImageSourceCopyTypeIdentifiers(void) API_AVAILABLE(ios(4.0));
CGImageSourceRef __nullable CGImageSourceCreateWithDataProvider(CGDataProviderRef provider, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
CGImageSourceRef __nullable CGImageSourceCreateWithData(CFDataRef data, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
CGImageSourceRef __nullable CGImageSourceCreateWithURL(CFURLRef url, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
CFStringRef __nullable CGImageSourceGetType(CGImageSourceRef isrc) API_AVAILABLE(ios(4.0));
size_t CGImageSourceGetCount(CGImageSourceRef isrc) API_AVAILABLE(ios(4.0));
CFDictionaryRef __nullable CGImageSourceCopyProperties(CGImageSourceRef isrc, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
CFDictionaryRef __nullable CGImageSourceCopyPropertiesAtIndex(CGImageSourceRef isrc, size_t index, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
/* Asks for an image decoded to standard or high dynamic range. */
IMAGEIO_EXTERN const CFStringRef kCGImageSourceDecodeRequest API_AVAILABLE(ios(17.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceDecodeToHDR API_AVAILABLE(ios(17.0));
IMAGEIO_EXTERN const CFStringRef kCGImageSourceDecodeToSDR API_AVAILABLE(ios(17.0));
IMAGEIO_EXTERN void CGImageSourceRemoveCacheAtIndex(CGImageSourceRef isrc, size_t index) API_AVAILABLE(ios(7.0));
CGImageRef __nullable CGImageSourceCreateImageAtIndex(CGImageSourceRef isrc, size_t index, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
CGImageRef __nullable CGImageSourceCreateThumbnailAtIndex(CGImageSourceRef isrc, size_t index, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
CGImageSourceRef CGImageSourceCreateIncremental(CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
void CGImageSourceUpdateData(CGImageSourceRef isrc, CFDataRef data, bool final) API_AVAILABLE(ios(4.0));
CGImageSourceStatus CGImageSourceGetStatus(CGImageSourceRef isrc) API_AVAILABLE(ios(4.0));
CGImageSourceStatus CGImageSourceGetStatusAtIndex(CGImageSourceRef isrc, size_t index) API_AVAILABLE(ios(4.0));
size_t CGImageSourceGetPrimaryImageIndex(CGImageSourceRef isrc) API_AVAILABLE(ios(12.0));
__END_DECLS
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
