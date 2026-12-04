/* cerise: CGPattern, a cell drawn repeatedly to fill or stroke.
   Written from developer.apple.com/documentation/coregraphics/cgpattern. */
#ifndef __CERISE_CGPATTERN__
#define __CERISE_CGPATTERN__
#include <CoreGraphics/CGBase.h>
#include <CoreGraphics/CGGeometry.h>
#include <CoreGraphics/CGAffineTransform.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGPattern *CGPatternRef;
typedef CF_ENUM(int32_t, CGPatternTiling) {
    kCGPatternTilingNoDistortion,
    kCGPatternTilingConstantSpacingMinimalDistortion,
    kCGPatternTilingConstantSpacing,
};
typedef struct CF_BRIDGED_TYPE(id) CGContext *CGContextRef;
/* Draws one cell of the pattern into the context. */
typedef void (*CGPatternDrawPatternCallback)(void * _Nullable info, CGContextRef context);
typedef void (*CGPatternReleaseInfoCallback)(void * _Nullable info);
struct CGPatternCallbacks {
    unsigned int version;
    CGPatternDrawPatternCallback _Nullable drawPattern;
    CGPatternReleaseInfoCallback _Nullable releaseInfo;
};
typedef struct CGPatternCallbacks CGPatternCallbacks;
CG_EXTERN CFTypeID CGPatternGetTypeID(void);
CG_EXTERN CGPatternRef _Nullable CGPatternRetain(CGPatternRef _Nullable pattern);
CG_EXTERN void CGPatternRelease(CGPatternRef _Nullable pattern);
CG_EXTERN CGPatternRef _Nullable CGPatternCreate(void * _Nullable info, CGRect bounds, CGAffineTransform matrix, CGFloat xStep, CGFloat yStep, CGPatternTiling tiling, bool isColored, const CGPatternCallbacks * _Nullable callbacks);
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
