/* cerise: vImage. A subset: the box and tent blurs and matrix multiply
   React Native and Firefox use, buffers,
   conversion to and from CGImage and between Core Graphics formats,
   scaling, channel and Y'CbCr conversions, and colour spaces built from
   primaries and transfer functions.

   Written from Apple's public vImage documentation
   (developer.apple.com/documentation/accelerate/vimage). */
#ifndef _CERISE_VIMAGE_H_
#define _CERISE_VIMAGE_H_
#include <stddef.h>
#include <stdint.h>
#include <CoreGraphics/CoreGraphics.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef unsigned long vImagePixelCount;
typedef long vImage_Error;
typedef unsigned int vImage_Flags;
typedef struct vImage_Buffer {
    void *data;
    vImagePixelCount height;
    vImagePixelCount width;
    size_t rowBytes;
} vImage_Buffer;
typedef uint8_t Pixel_8888[4];
enum {
    kvImageNoError = 0,
    kvImageRoiLargerThanInputBuffer = -21766,
    kvImageInvalidKernelSize = -21767,
    kvImageInvalidEdgeStyle = -21768,
    kvImageInvalidOffset_X = -21769,
    kvImageInvalidOffset_Y = -21770,
    kvImageMemoryAllocationError = -21771,
    kvImageNullPointerArgument = -21772,
    kvImageInvalidParameter = -21773,
    kvImageBufferSizeMismatch = -21774,
    kvImageUnknownFlagsBit = -21775,
};
enum {
    kvImageNoFlags = 0,
    kvImageLeaveAlphaUnchanged = 1,
    kvImageCopyInPlace = 2,
    kvImageBackgroundColorFill = 4,
    kvImageEdgeExtend = 8,
    kvImageDoNotTile = 16,
    kvImageHighQualityResampling = 32,
    kvImageTruncateKernel = 64,
    kvImageGetTempBufferSize = 0x80,
    kvImagePrintDiagnosticsToConsole = 0x100,
    kvImageNoAllocate = 0x200,
    kvImageHDRContent = 0x400,
    kvImageDoNotClamp = 0x800,
};
typedef uint8_t Pixel_88[2];
typedef uint16_t Pixel_16U;
typedef float Pixel_F;
typedef uint16_t Pixel_ARGB_16U[4];
typedef float Pixel_FFFF[4];

/* How a vImage buffer's pixels map to a CGImage's. */
typedef struct vImage_CGImageFormat {
    uint32_t bitsPerComponent;
    uint32_t bitsPerPixel;
    CGColorSpaceRef _Nullable colorSpace;
    CGBitmapInfo bitmapInfo;
    uint32_t version;
    const CGFloat *_Nullable decode;
    CGColorRenderingIntent renderingIntent;
} vImage_CGImageFormat;
typedef struct vImageConverter *vImageConverterRef;

/* Colour spaces described by primaries and a transfer function. */
typedef struct vImageWhitePoint {
    float white_x;
    float white_y;
} vImageWhitePoint;
typedef struct vImageRGBPrimaries {
    float red_x, green_x, blue_x, white_x;
    float red_y, green_y, blue_y, white_y;
} vImageRGBPrimaries;
typedef struct vImageTransferFunction {
    CGFloat c0, c1, c2, c3, gamma, cutoff, c4, c5;
} vImageTransferFunction;

/* Y'CbCr to ARGB conversion. */
typedef struct vImage_YpCbCrPixelRange {
    int32_t Yp_bias;
    int32_t CbCr_bias;
    int32_t YpRangeMax;
    int32_t CbCrRangeMax;
    int32_t YpMax;
    int32_t YpMin;
    int32_t CbCrMax;
    int32_t CbCrMin;
} vImage_YpCbCrPixelRange;
typedef struct vImage_YpCbCrToARGBMatrix {
    float Yp;
    float Cr_R;
    float Cr_G;
    float Cb_G;
    float Cb_B;
} vImage_YpCbCrToARGBMatrix;
/* Filled in by vImageConvert_YpCbCrToARGB_GenerateConversion. */
typedef struct vImage_YpCbCrToARGB {
    uint8_t opaque[128];
} __attribute__((aligned(16))) vImage_YpCbCrToARGB;
typedef enum {
    kvImage422CbYpCrYp8 = 0,
    kvImage422YpCbYpCr8 = 1,
    kvImage422CbYpCrYp8_AA8 = 2,
    kvImage422CrYpCbYpCbYpCbYpCrYpCrYp10 = 3,
    kvImage422CbYpCrYp16 = 4,
    kvImage444CbYpCrA8 = 5,
    kvImage444CrYpCb8 = 6,
    kvImage444CbYpCrA16 = 7,
    kvImage444AYpCbCr8 = 8,
    kvImage444AYpCbCr16 = 9,
    kvImage444CrYpCb10 = 10,
    kvImage420Yp8_Cb8_Cr8 = 11,
    kvImage420Yp8_CbCr8 = 12,
} vImageYpCbCrType;
typedef enum {
    kvImageARGB8888 = 0,
    kvImageARGB16U = 1,
    kvImageARGB16Q12 = 2,
} vImageARGBType;
extern vImage_Error vImageBoxConvolve_ARGB8888(const vImage_Buffer *src, const vImage_Buffer *dest, void *tempBuffer, vImagePixelCount srcOffsetToROI_X, vImagePixelCount srcOffsetToROI_Y, uint32_t kernel_height, uint32_t kernel_width, const Pixel_8888 backgroundColor, vImage_Flags flags) API_AVAILABLE(ios(5.0));
/* A tent (triangle) blur, as vImageBoxConvolve_ARGB8888 takes it. */
extern vImage_Error vImageTentConvolve_ARGB8888(const vImage_Buffer *src, const vImage_Buffer *dest, void *tempBuffer, vImagePixelCount srcOffsetToROI_X, vImagePixelCount srcOffsetToROI_Y, uint32_t kernel_height, uint32_t kernel_width, const Pixel_8888 backgroundColor, vImage_Flags flags) API_AVAILABLE(ios(5.0));
/* Each pixel's four channels times a 4x4 matrix, divided by divisor, with
   optional biases before and after. */
extern vImage_Error vImageMatrixMultiply_ARGB8888(const vImage_Buffer *src, const vImage_Buffer *dest, const int16_t matrix[16], int32_t divisor, const int16_t *pre_bias, const int32_t *post_bias, vImage_Flags flags) API_AVAILABLE(ios(5.0));

/* Buffers and CGImage. */
extern vImage_Error vImageBuffer_Init(vImage_Buffer *buf, vImagePixelCount height, vImagePixelCount width, uint32_t pixelBits, vImage_Flags flags) API_AVAILABLE(ios(7.0));
extern vImage_Error vImageBuffer_InitWithCGImage(vImage_Buffer *buf, vImage_CGImageFormat *format, const CGFloat *_Nullable backgroundColor, CGImageRef image, vImage_Flags flags) API_AVAILABLE(ios(7.0));
extern CGImageRef _Nullable vImageCreateCGImageFromBuffer(const vImage_Buffer *buf, const vImage_CGImageFormat *format, void (*_Nullable callback)(void *_Nullable userData, void *buf_data), void *_Nullable userData, vImage_Flags flags, vImage_Error *_Nullable error) CF_RETURNS_RETAINED API_AVAILABLE(ios(7.0));

/* Converting between Core Graphics formats. */
extern vImageConverterRef _Nullable vImageConverter_CreateWithCGImageFormat(const vImage_CGImageFormat *srcFormat, const vImage_CGImageFormat *destFormat, const CGFloat *_Nullable backgroundColor, vImage_Flags flags, vImage_Error *_Nullable error) API_AVAILABLE(ios(7.0));
extern void vImageConverter_Release(vImageConverterRef _Nullable converter) API_AVAILABLE(ios(7.0));
extern vImage_Error vImageConvert_AnyToAny(const vImageConverterRef converter, const vImage_Buffer *srcs, const vImage_Buffer *dests, void *_Nullable tempBuffer, vImage_Flags flags) API_AVAILABLE(ios(7.0));

/* Scaling. */
extern vImage_Error vImageScale_ARGB8888(const vImage_Buffer *src, const vImage_Buffer *dest, void *_Nullable tempBuffer, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageScale_ARGB16U(const vImage_Buffer *src, const vImage_Buffer *dest, void *_Nullable tempBuffer, vImage_Flags flags) API_AVAILABLE(ios(7.0));
extern vImage_Error vImageScale_ARGBFFFF(const vImage_Buffer *src, const vImage_Buffer *dest, void *_Nullable tempBuffer, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageScale_Planar8(const vImage_Buffer *src, const vImage_Buffer *dest, void *_Nullable tempBuffer, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageScale_Planar16U(const vImage_Buffer *src, const vImage_Buffer *dest, void *_Nullable tempBuffer, vImage_Flags flags) API_AVAILABLE(ios(8.0));
extern vImage_Error vImageScale_PlanarF(const vImage_Buffer *src, const vImage_Buffer *dest, void *_Nullable tempBuffer, vImage_Flags flags) API_AVAILABLE(ios(5.0));

/* Channel layout conversions. */
extern vImage_Error vImageConvert_ARGB8888toRGB888(const vImage_Buffer *src, const vImage_Buffer *dest, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageConvert_ARGB16UtoRGB16U(const vImage_Buffer *src, const vImage_Buffer *dest, vImage_Flags flags) API_AVAILABLE(ios(7.0));
extern vImage_Error vImageConvert_ARGBFFFFtoRGBFFF(const vImage_Buffer *src, const vImage_Buffer *dest, vImage_Flags flags) API_AVAILABLE(ios(7.0));
extern vImage_Error vImageConvert_ARGB8888toPlanar8(const vImage_Buffer *srcARGB, const vImage_Buffer *destA, const vImage_Buffer *destR, const vImage_Buffer *destG, const vImage_Buffer *destB, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageConvert_ARGB16UtoPlanar16U(const vImage_Buffer *srcARGB, const vImage_Buffer *destA, const vImage_Buffer *destR, const vImage_Buffer *destG, const vImage_Buffer *destB, vImage_Flags flags) API_AVAILABLE(ios(7.0));
extern vImage_Error vImageConvert_Planar8toARGB8888(const vImage_Buffer *srcA, const vImage_Buffer *srcR, const vImage_Buffer *srcG, const vImage_Buffer *srcB, const vImage_Buffer *dest, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageConvert_Planar16UtoARGB16U(const vImage_Buffer *srcA, const vImage_Buffer *srcR, const vImage_Buffer *srcG, const vImage_Buffer *srcB, const vImage_Buffer *dest, vImage_Flags flags) API_AVAILABLE(ios(7.0));
extern vImage_Error vImageConvert_Planar8toRGB888(const vImage_Buffer *planarRed, const vImage_Buffer *planarGreen, const vImage_Buffer *planarBlue, const vImage_Buffer *rgbDest, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageConvert_16UToF(const vImage_Buffer *src, const vImage_Buffer *dest, float offset, float scale, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageConvert_FTo16U(const vImage_Buffer *src, const vImage_Buffer *dest, float offset, float scale, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageOverwriteChannelsWithScalar_Planar16U(Pixel_16U scalar, const vImage_Buffer *dest, vImage_Flags flags) API_AVAILABLE(ios(8.0));
extern vImage_Error vImageOverwriteChannels_ARGB8888(const vImage_Buffer *newSrc, const vImage_Buffer *origSrc, const vImage_Buffer *dest, uint8_t copyMask, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageConvert_ChunkyToPlanar8(const void *_Nonnull srcChannels[_Nonnull], const vImage_Buffer *_Nonnull destPlanarBuffers[_Nonnull], unsigned int channelCount, size_t srcStrideBytes, vImagePixelCount srcWidth, vImagePixelCount srcHeight, size_t srcRowBytes, vImage_Flags flags) API_AVAILABLE(ios(5.0));
extern vImage_Error vImageConvert_PlanarToChunky8(const vImage_Buffer *_Nonnull srcPlanarBuffers[_Nonnull], void *_Nonnull destChannels[_Nonnull], unsigned int channelCount, size_t destStrideBytes, vImagePixelCount destWidth, vImagePixelCount destHeight, size_t destRowBytes, vImage_Flags flags) API_AVAILABLE(ios(5.0));

/* Y'CbCr to ARGB. */
extern vImage_Error vImageConvert_YpCbCrToARGB_GenerateConversion(const vImage_YpCbCrToARGBMatrix *matrix, const vImage_YpCbCrPixelRange *pixelRange, vImage_YpCbCrToARGB *outInfo, vImageYpCbCrType inYpCbCrType, vImageARGBType outARGBType, vImage_Flags flags) API_AVAILABLE(ios(8.0));
extern vImage_Error vImageConvert_420Yp8_Cb8_Cr8ToARGB8888(const vImage_Buffer *srcYp, const vImage_Buffer *srcCb, const vImage_Buffer *srcCr, const vImage_Buffer *dest, const vImage_YpCbCrToARGB *info, const uint8_t permuteMap[_Nullable 4], const uint8_t alpha, vImage_Flags flags) API_AVAILABLE(ios(8.0));
extern vImage_Error vImageConvert_422YpCbYpCr8ToARGB8888(const vImage_Buffer *src, const vImage_Buffer *dest, const vImage_YpCbCrToARGB *info, const uint8_t permuteMap[_Nullable 4], const uint8_t alpha, vImage_Flags flags) API_AVAILABLE(ios(8.0));
extern vImage_Error vImageConvert_444CrYpCb8ToARGB8888(const vImage_Buffer *src, const vImage_Buffer *dest, const vImage_YpCbCrToARGB *info, const uint8_t permuteMap[_Nullable 4], const uint8_t alpha, vImage_Flags flags) API_AVAILABLE(ios(8.0));
extern vImage_Error vImageConvert_444AYpCbCr16ToARGB16U(const vImage_Buffer *src, const vImage_Buffer *dest, const vImage_YpCbCrToARGB *info, const uint8_t permuteMap[_Nullable 4], vImage_Flags flags) API_AVAILABLE(ios(8.0));

/* Colour spaces from primaries, white point and transfer function. */
extern CGColorSpaceRef _Nullable vImageCreateRGBColorSpaceWithPrimariesAndTransferFunction(const vImageRGBPrimaries *primaries, const vImageTransferFunction *tf, CGColorRenderingIntent intent, vImage_Flags flags, vImage_Error *_Nullable error) CF_RETURNS_RETAINED API_AVAILABLE(ios(8.0));
extern CGColorSpaceRef _Nullable vImageCreateMonochromeColorSpaceWithWhitePointAndTransferFunction(const vImageWhitePoint *whitePoint, const vImageTransferFunction *tf, CGColorRenderingIntent intent, vImage_Flags flags, vImage_Error *_Nullable error) CF_RETURNS_RETAINED API_AVAILABLE(ios(8.0));
#ifdef __cplusplus
}
#endif
#endif
