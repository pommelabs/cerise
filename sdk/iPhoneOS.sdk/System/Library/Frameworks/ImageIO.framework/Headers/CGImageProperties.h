/* cerise: the image property keys of CGImageSource and
   CGImageDestination dictionaries. A subset: size, orientation, colour and
   the main dictionaries. */
#ifndef CGIMAGEPROPERTIES_H_
#define CGIMAGEPROPERTIES_H_
#include <ImageIO/ImageIOBase.h>
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyFileSize API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyPixelHeight API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyPixelWidth API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyDPIHeight API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyDPIWidth API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyDepth API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyOrientation API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyIsFloat API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHasAlpha API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModel API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyProfileName API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyTIFFDictionary API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFDictionary API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyJFIFDictionary API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyExifDictionary API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyPNGDictionary API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyIPTCDictionary API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGPSDictionary API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFDelayTime API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFUnclampedDelayTime API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFLoopCount API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelRGB API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelGray API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelCMYK API_AVAILABLE(ios(4.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelLab API_AVAILABLE(ios(4.0));
/* Animated PNG, HEIF image sequence and WebP frame properties. */
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyAPNGLoopCount API_AVAILABLE(ios(8.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyAPNGDelayTime API_AVAILABLE(ios(8.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyAPNGUnclampedDelayTime API_AVAILABLE(ios(8.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSDictionary API_AVAILABLE(ios(13.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSLoopCount API_AVAILABLE(ios(13.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSDelayTime API_AVAILABLE(ios(13.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSUnclampedDelayTime API_AVAILABLE(ios(13.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPDictionary API_AVAILABLE(ios(14.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPLoopCount API_AVAILABLE(ios(14.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPDelayTime API_AVAILABLE(ios(14.0));
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPUnclampedDelayTime API_AVAILABLE(ios(14.0));
typedef CF_CLOSED_ENUM(uint32_t, CGImagePropertyOrientation) {
    kCGImagePropertyOrientationUp = 1,
    kCGImagePropertyOrientationUpMirrored,
    kCGImagePropertyOrientationDown,
    kCGImagePropertyOrientationDownMirrored,
    kCGImagePropertyOrientationLeftMirrored,
    kCGImagePropertyOrientationRight,
    kCGImagePropertyOrientationRightMirrored,
    kCGImagePropertyOrientationLeft,
};
__END_DECLS
CF_ASSUME_NONNULL_END
#endif
