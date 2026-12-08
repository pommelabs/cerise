/* cerise: CGColor. */
#ifndef __CERISE_CGCOLOR__
#define __CERISE_CGCOLOR__
#include <CoreGraphics/CGBase.h>
#include <CoreGraphics/CGColorSpace.h>
#include <CoreGraphics/CGPattern.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGColor *CGColorRef;
CG_EXTERN CGColorRef CGColorCreateGenericGray(CGFloat gray, CGFloat alpha) API_AVAILABLE(ios(13.0));
CG_EXTERN CGColorRef CGColorCreateGenericRGB(CGFloat red, CGFloat green, CGFloat blue, CGFloat alpha) API_AVAILABLE(ios(13.0));
CG_EXTERN CGColorRef CGColorCreateSRGB(CGFloat red, CGFloat green, CGFloat blue, CGFloat alpha) API_AVAILABLE(ios(13.0));
CG_EXTERN CGColorRef _Nullable CGColorGetConstantColor(CFStringRef _Nullable colorName) API_AVAILABLE(ios(14.0));
CG_EXTERN CGColorRef _Nullable CGColorCreate(CGColorSpaceRef _Nullable space, const CGFloat * _Nullable components);
CG_EXTERN CGColorRef _Nullable CGColorCreateWithPattern(CGColorSpaceRef _Nullable space, CGPatternRef _Nullable pattern, const CGFloat * _Nullable components);
CG_EXTERN CGColorRef _Nullable CGColorCreateCopy(CGColorRef _Nullable color);
CG_EXTERN CGColorRef _Nullable CGColorCreateCopyWithAlpha(CGColorRef _Nullable color, CGFloat alpha);
CG_EXTERN CGColorRef _Nullable CGColorCreateCopyByMatchingToColorSpace(CGColorSpaceRef _Nullable, CGColorRenderingIntent intent, CGColorRef _Nullable color, CFDictionaryRef _Nullable options) API_AVAILABLE(ios(9.0));
CG_EXTERN CGColorRef _Nullable CGColorRetain(CGColorRef _Nullable color);
CG_EXTERN void CGColorRelease(CGColorRef _Nullable color);
CG_EXTERN bool CGColorEqualToColor(CGColorRef _Nullable color1, CGColorRef _Nullable color2);
CG_EXTERN size_t CGColorGetNumberOfComponents(CGColorRef _Nullable color);
CG_EXTERN const CGFloat * _Nullable CGColorGetComponents(CGColorRef _Nullable color);
CG_EXTERN CGFloat CGColorGetAlpha(CGColorRef _Nullable color);
CG_EXTERN CGColorSpaceRef _Nullable CGColorGetColorSpace(CGColorRef _Nullable color);
CG_EXTERN CGPatternRef _Nullable CGColorGetPattern(CGColorRef _Nullable color);
CG_EXTERN CFTypeID CGColorGetTypeID(void);
CG_EXTERN const CFStringRef kCGColorWhite API_AVAILABLE(ios(14.0));
CG_EXTERN const CFStringRef kCGColorBlack API_AVAILABLE(ios(14.0));
CG_EXTERN const CFStringRef kCGColorClear API_AVAILABLE(ios(14.0));
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
