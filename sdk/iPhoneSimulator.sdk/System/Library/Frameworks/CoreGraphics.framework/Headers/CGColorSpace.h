/* cerise: CGColorSpace. */
#ifndef __CERISE_CGCOLORSPACE__
#define __CERISE_CGCOLORSPACE__
#include <CoreGraphics/CGBase.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGColorSpace *CGColorSpaceRef;
typedef CF_ENUM(int, CGColorRenderingIntent) {
    kCGRenderingIntentDefault CF_SWIFT_NAME(defaultIntent) = 0,
    kCGRenderingIntentAbsoluteColorimetric CF_SWIFT_NAME(absoluteColorimetric) = 1,
    kCGRenderingIntentRelativeColorimetric CF_SWIFT_NAME(relativeColorimetric) = 2,
    kCGRenderingIntentPerceptual CF_SWIFT_NAME(perceptual) = 3,
    kCGRenderingIntentSaturation CF_SWIFT_NAME(saturation) = 4,
};
typedef CF_ENUM(int, CGColorSpaceModel) {
    kCGColorSpaceModelUnknown = -1,
    kCGColorSpaceModelMonochrome = 0,
    kCGColorSpaceModelRGB = 1,
    kCGColorSpaceModelCMYK = 2,
    kCGColorSpaceModelLab = 3,
    kCGColorSpaceModelDeviceN = 4,
    kCGColorSpaceModelIndexed = 5,
    kCGColorSpaceModelPattern = 6,
    kCGColorSpaceModelXYZ = 7,
};
CG_EXTERN const CFStringRef kCGColorSpaceGenericGrayGamma2_2 API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceSRGB API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceExtendedSRGB API_AVAILABLE(ios(10.0));
CG_EXTERN const CFStringRef kCGColorSpaceLinearSRGB API_AVAILABLE(ios(10.0));
CG_EXTERN const CFStringRef kCGColorSpaceExtendedLinearSRGB API_AVAILABLE(ios(10.0));
CG_EXTERN const CFStringRef kCGColorSpaceDisplayP3 API_AVAILABLE(ios(9.3));
CG_EXTERN const CFStringRef kCGColorSpaceDCIP3 API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceAdobeRGB1998 API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceITUR_709 API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceITUR_2100_HLG API_AVAILABLE(ios(14.0));
CG_EXTERN const CFStringRef kCGColorSpaceITUR_2100_PQ API_AVAILABLE(ios(14.0));
CG_EXTERN const CFStringRef kCGColorSpaceExtendedLinearDisplayP3 API_AVAILABLE(ios(12.3));
CG_EXTERN const CFStringRef kCGColorSpaceExtendedLinearITUR_2020 API_AVAILABLE(ios(12.3));
CG_EXTERN const CFStringRef kCGColorSpaceExtendedDisplayP3 API_AVAILABLE(ios(14.0));
CG_EXTERN const CFStringRef kCGColorSpaceGenericRGBLinear API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceGenericGray API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceExtendedGray API_AVAILABLE(ios(10.0));
CG_EXTERN const CFStringRef kCGColorSpaceLinearGray API_AVAILABLE(ios(10.0));
CG_EXTERN const CFStringRef kCGColorSpaceExtendedLinearGray API_AVAILABLE(ios(10.0));
CG_EXTERN const CFStringRef kCGColorSpaceITUR_2020 API_AVAILABLE(ios(9.0));
CG_EXTERN const CFStringRef kCGColorSpaceITUR_2020_HLG API_AVAILABLE(ios(12.6));
CG_EXTERN const CFStringRef kCGColorSpaceITUR_2020_PQ API_AVAILABLE(ios(13.4));
CG_EXTERN const CFStringRef kCGColorSpaceDisplayP3_HLG API_AVAILABLE(ios(12.6));
CG_EXTERN const CFStringRef kCGColorSpaceDisplayP3_PQ API_AVAILABLE(ios(13.4));
CG_EXTERN const CFStringRef kCGColorSpaceDisplayP3_PQ_EOTF API_DEPRECATED("Use kCGColorSpaceDisplayP3_PQ", ios(12.6, 13.4));
CG_EXTERN const CFStringRef kCGColorSpaceITUR_2020_PQ_EOTF API_DEPRECATED("Use kCGColorSpaceITUR_2020_PQ", ios(12.6, 13.4));
CG_EXTERN const CFStringRef kCGColorSpaceGenericRGB API_AVAILABLE(ios(9.0));
CG_EXTERN CGColorSpaceRef CGColorSpaceCreateDeviceGray(void);
CG_EXTERN CGColorSpaceRef CGColorSpaceCreateDeviceRGB(void);
CG_EXTERN CGColorSpaceRef CGColorSpaceCreateDeviceCMYK(void);
CG_EXTERN CGColorSpaceRef _Nullable CGColorSpaceCreateWithName(CFStringRef _Nullable name);
CG_EXTERN CGColorSpaceRef _Nullable CGColorSpaceCreatePattern(CGColorSpaceRef _Nullable baseSpace);
CG_EXTERN CGColorSpaceRef _Nullable CGColorSpaceRetain(CGColorSpaceRef _Nullable space);
CG_EXTERN void CGColorSpaceRelease(CGColorSpaceRef _Nullable space);
CG_EXTERN CFStringRef _Nullable CGColorSpaceGetName(CGColorSpaceRef _Nullable space) API_AVAILABLE(ios(11.0));
CG_EXTERN CFStringRef _Nullable CGColorSpaceCopyName(CGColorSpaceRef _Nullable space) API_AVAILABLE(ios(10.0));
CG_EXTERN CFTypeID CGColorSpaceGetTypeID(void);
CG_EXTERN size_t CGColorSpaceGetNumberOfComponents(CGColorSpaceRef _Nullable space);
CG_EXTERN CGColorSpaceModel CGColorSpaceGetModel(CGColorSpaceRef _Nullable space);
CG_EXTERN bool CGColorSpaceIsWideGamutRGB(CGColorSpaceRef) API_AVAILABLE(ios(10.0));
CG_EXTERN bool CGColorSpaceSupportsOutput(CGColorSpaceRef space) API_AVAILABLE(ios(10.0));
CG_EXTERN CGColorSpaceRef _Nullable CGColorSpaceCreateWithICCData(CFTypeRef _Nullable data) API_AVAILABLE(ios(10.0));
CG_EXTERN CGColorSpaceRef _Nullable CGColorSpaceCreateWithICCProfile(CFDataRef _Nullable data);
CG_EXTERN CFDataRef _Nullable CGColorSpaceCopyICCData(CGColorSpaceRef _Nullable space) API_AVAILABLE(ios(10.0));
CG_EXTERN CFDataRef _Nullable CGColorSpaceCopyICCProfile(CGColorSpaceRef _Nullable space);
CG_EXTERN bool CGColorSpaceUsesITUR_2100TF(CGColorSpaceRef space) API_AVAILABLE(ios(14.0));
CG_EXTERN bool CGColorSpaceUsesExtendedRange(CGColorSpaceRef space) API_AVAILABLE(ios(10.0));
CG_EXTERN bool CGColorSpaceIsHDR(CGColorSpaceRef space) API_AVAILABLE(ios(13.0));
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
