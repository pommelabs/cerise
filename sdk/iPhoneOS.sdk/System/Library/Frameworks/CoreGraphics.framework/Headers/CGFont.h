/* cerise: CGFont. */
#ifndef __CERISE_CGFONT__
#define __CERISE_CGFONT__
#include <CoreGraphics/CGBase.h>
#include <CoreGraphics/CGDataProvider.h>
#include <CoreGraphics/CGGeometry.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGFont *CGFontRef;
typedef unsigned short CGGlyph;
CG_EXTERN CFTypeID CGFontGetTypeID(void);
CG_EXTERN CGFontRef _Nullable CGFontCreateWithDataProvider(CGDataProviderRef _Nullable provider);
CG_EXTERN CGFontRef _Nullable CGFontCreateWithFontName(CFStringRef _Nullable name);
CG_EXTERN CGFontRef _Nullable CGFontRetain(CGFontRef _Nullable font);
CG_EXTERN void CGFontRelease(CGFontRef _Nullable font);
CG_EXTERN CFStringRef _Nullable CGFontCopyPostScriptName(CGFontRef _Nullable font);
CG_EXTERN CFStringRef _Nullable CGFontCopyFullName(CGFontRef _Nullable font);
CG_EXTERN int CGFontGetUnitsPerEm(CGFontRef _Nullable font);
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
