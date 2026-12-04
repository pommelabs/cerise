/* cerise: the image property keys of CGImageSource and
   CGImageDestination dictionaries. A subset: size, orientation, colour and
   the main dictionaries. */
#ifndef CGIMAGEPROPERTIES_H_
#define CGIMAGEPROPERTIES_H_
#include <ImageIO/ImageIOBase.h>
CF_ASSUME_NONNULL_BEGIN
__BEGIN_DECLS
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyFileSize;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyPixelHeight;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyPixelWidth;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyDPIHeight;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyDPIWidth;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyDepth;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyOrientation;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyIsFloat;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHasAlpha;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModel;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyProfileName;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyTIFFDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyJFIFDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyExifDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyPNGDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyIPTCDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGPSDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFDelayTime;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFUnclampedDelayTime;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyGIFLoopCount;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelRGB;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelGray;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelCMYK;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyColorModelLab;
/* Animated PNG, HEIF image sequence and WebP frame properties. */
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyAPNGLoopCount;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyAPNGDelayTime;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyAPNGUnclampedDelayTime;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSLoopCount;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSDelayTime;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyHEICSUnclampedDelayTime;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPDictionary;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPLoopCount;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPDelayTime;
IMAGEIO_EXTERN const CFStringRef kCGImagePropertyWebPUnclampedDelayTime;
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
