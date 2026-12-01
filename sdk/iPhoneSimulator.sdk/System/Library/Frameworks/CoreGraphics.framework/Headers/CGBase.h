/* cerise: CoreGraphics base definitions. */
#ifndef __CERISE_CGBASE__
#define __CERISE_CGBASE__
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <float.h>
#include <TargetConditionals.h>
#include <Availability.h>
#include <CoreFoundation/CoreFoundation.h>
#define CG_EXTERN_C_BEGIN CF_EXTERN_C_BEGIN
#define CG_EXTERN_C_END CF_EXTERN_C_END
#define CG_EXTERN CF_EXPORT
#define CG_LOCAL extern __attribute__((visibility("hidden")))
#define CG_INLINE static inline
#define CG_AVAILABLE_STARTING(...)
#define CG_AVAILABLE_BUT_DEPRECATED(...)
#define CG_OBSOLETE __attribute__((deprecated))
#define CG_BOXABLE __attribute__((objc_boxable))
#define CG_UNAVAILABLE_DESKTOP
#define CG_UNAVAILABLE_EMBEDDED
#define CG_PRINTF_FORMAT_ARG(i)
#define CF_IMPLICIT_BRIDGING_ENABLED_IF_AVAILABLE CF_IMPLICIT_BRIDGING_ENABLED
#define CG_NULLABLE _Nullable
typedef double CGFloat;
#define CGFLOAT_TYPE double
#define CGFLOAT_IS_DOUBLE 1
#define CGFLOAT_MIN DBL_MIN
#define CGFLOAT_MAX DBL_MAX
#define CGFLOAT_EPSILON DBL_EPSILON
#define CGFLOAT_DEFINED 1
#endif
