/* cerise: CGImageDestination, which writes images to data or a URL in a
   chosen format. */
#ifndef CGIMAGEDESTINATION_H_
#define CGIMAGEDESTINATION_H_
#include <ImageIO/ImageIOBase.h>
#include <ImageIO/CGImageSource.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
typedef struct CF_BRIDGED_TYPE(id) CGImageDestination *CGImageDestinationRef;
/* Asks for an image encoded as standard range, ISO HDR, or SDR with an
   ISO gain map. */
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationEncodeRequest API_AVAILABLE(ios(18.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationEncodeToSDR API_AVAILABLE(ios(18.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationEncodeToISOHDR API_AVAILABLE(ios(18.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationEncodeToISOGainmap API_AVAILABLE(ios(18.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationRequestedFileSize;
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationLossyCompressionQuality API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationBackgroundColor API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationImageMaxPixelSize API_AVAILABLE(ios(8.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationEmbedThumbnail API_AVAILABLE(ios(8.0));
IMAGEIO_EXTERN const CFStringRef kCGImageDestinationOptimizeColorForSharing API_AVAILABLE(ios(9.3));
CFTypeID CGImageDestinationGetTypeID(void) API_AVAILABLE(ios(4.0));
CFArrayRef CGImageDestinationCopyTypeIdentifiers(void) API_AVAILABLE(ios(4.0));
CGImageDestinationRef __nullable CGImageDestinationCreateWithData(CFMutableDataRef data, CFStringRef type, size_t count, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
CGImageDestinationRef __nullable CGImageDestinationCreateWithURL(CFURLRef url, CFStringRef type, size_t count, CFDictionaryRef __nullable options) API_AVAILABLE(ios(4.0));
void CGImageDestinationSetProperties(CGImageDestinationRef idst, CFDictionaryRef __nullable properties) API_AVAILABLE(ios(4.0));
void CGImageDestinationAddImage(CGImageDestinationRef idst, CGImageRef image, CFDictionaryRef __nullable properties) API_AVAILABLE(ios(4.0));
void CGImageDestinationAddImageFromSource(CGImageDestinationRef idst, CGImageSourceRef isrc, size_t index, CFDictionaryRef __nullable properties) API_AVAILABLE(ios(4.0));
bool CGImageDestinationFinalize(CGImageDestinationRef idst) API_AVAILABLE(ios(4.0));
__END_DECLS
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
