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
/* Lower-case spellings that code written against Core Graphics uses too
   (SDWebImage, for example). */
#define cg_nullable _Nullable
#define cg_nonnull _Nonnull
/* CGFloat is defined in <CoreFoundation/CFCGTypes.h>. */
#endif
