/* cerise: CGGradient. */
#ifndef __CERISE_CGGRADIENT__
#define __CERISE_CGGRADIENT__
#include <CoreGraphics/CGBase.h>
#include <CoreGraphics/CGColorSpace.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGGradient *CGGradientRef;
typedef CF_OPTIONS(unsigned int, CGGradientDrawingOptions) {
    kCGGradientDrawsBeforeStartLocation = 1,
    kCGGradientDrawsAfterEndLocation = 2,
};
CG_EXTERN CFTypeID CGGradientGetTypeID(void);
CG_EXTERN CGGradientRef _Nullable CGGradientCreateWithColorComponents(CGColorSpaceRef _Nullable space, const CGFloat * _Nullable components, const CGFloat * _Nullable locations, size_t count);
CG_EXTERN CGGradientRef _Nullable CGGradientCreateWithColors(CGColorSpaceRef _Nullable space, CFArrayRef _Nullable colors, const CGFloat * _Nullable locations);
CG_EXTERN CGGradientRef _Nullable CGGradientRetain(CGGradientRef _Nullable gradient);
CG_EXTERN void CGGradientRelease(CGGradientRef _Nullable gradient);
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
