/* cerise: CGPattern. */
#ifndef __CERISE_CGPATTERN__
#define __CERISE_CGPATTERN__
#include <CoreGraphics/CGBase.h>
CF_IMPLICIT_BRIDGING_ENABLED
CF_ASSUME_NONNULL_BEGIN
CG_EXTERN_C_BEGIN
typedef struct CF_BRIDGED_TYPE(id) CGPattern *CGPatternRef;
CG_EXTERN CFTypeID CGPatternGetTypeID(void);
CG_EXTERN CGPatternRef _Nullable CGPatternRetain(CGPatternRef _Nullable pattern);
CG_EXTERN void CGPatternRelease(CGPatternRef _Nullable pattern);
CG_EXTERN_C_END
CF_ASSUME_NONNULL_END
CF_IMPLICIT_BRIDGING_DISABLED
#endif
