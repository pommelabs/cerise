#ifndef __CERISE_CGBASE__
#define __CERISE_CGBASE__
#include <CoreFoundation/CoreFoundation.h>
#define CG_EXTERN CF_EXPORT
#define CG_INLINE static inline
typedef double CGFloat;
#define CGFLOAT_IS_DOUBLE 1
#define CGFLOAT_MIN __DBL_MIN__
#define CGFLOAT_MAX __DBL_MAX__
#endif
