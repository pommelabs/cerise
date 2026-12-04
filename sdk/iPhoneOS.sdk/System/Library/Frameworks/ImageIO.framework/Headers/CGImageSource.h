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
IMAGEIO_EXTERN const CFStringRef kCGImageSourceTypeIdentifierHint;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceShouldCache;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceShouldCacheImmediately;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceShouldAllowFloat;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceCreateThumbnailFromImageIfAbsent;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceCreateThumbnailFromImageAlways;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceThumbnailMaxPixelSize;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceCreateThumbnailWithTransform;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceSubsampleFactor;
CFTypeID CGImageSourceGetTypeID(void);
CFArrayRef CGImageSourceCopyTypeIdentifiers(void);
CGImageSourceRef __nullable CGImageSourceCreateWithDataProvider(CGDataProviderRef provider, CFDictionaryRef __nullable options);
CGImageSourceRef __nullable CGImageSourceCreateWithData(CFDataRef data, CFDictionaryRef __nullable options);
CGImageSourceRef __nullable CGImageSourceCreateWithURL(CFURLRef url, CFDictionaryRef __nullable options);
CFStringRef __nullable CGImageSourceGetType(CGImageSourceRef isrc);
size_t CGImageSourceGetCount(CGImageSourceRef isrc);
CFDictionaryRef __nullable CGImageSourceCopyProperties(CGImageSourceRef isrc, CFDictionaryRef __nullable options);
CFDictionaryRef __nullable CGImageSourceCopyPropertiesAtIndex(CGImageSourceRef isrc, size_t index, CFDictionaryRef __nullable options);
/* Asks for an image decoded to standard or high dynamic range. */
IMAGEIO_EXTERN const CFStringRef kCGImageSourceDecodeRequest;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceDecodeToHDR;
IMAGEIO_EXTERN const CFStringRef kCGImageSourceDecodeToSDR;
IMAGEIO_EXTERN void CGImageSourceRemoveCacheAtIndex(CGImageSourceRef isrc, size_t index);
CGImageRef __nullable CGImageSourceCreateImageAtIndex(CGImageSourceRef isrc, size_t index, CFDictionaryRef __nullable options);
CGImageRef __nullable CGImageSourceCreateThumbnailAtIndex(CGImageSourceRef isrc, size_t index, CFDictionaryRef __nullable options);
CGImageSourceRef CGImageSourceCreateIncremental(CFDictionaryRef __nullable options);
void CGImageSourceUpdateData(CGImageSourceRef isrc, CFDataRef data, bool final);
CGImageSourceStatus CGImageSourceGetStatus(CGImageSourceRef isrc);
CGImageSourceStatus CGImageSourceGetStatusAtIndex(CGImageSourceRef isrc, size_t index);
size_t CGImageSourceGetPrimaryImageIndex(CGImageSourceRef isrc);
__END_DECLS
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
