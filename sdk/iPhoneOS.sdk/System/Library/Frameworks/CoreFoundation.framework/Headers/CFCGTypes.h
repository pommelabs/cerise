/* cerise: CFCGTypes, the geometry types CoreGraphics and Foundation share.
   As in iOS 18 and later, CoreFoundation defines CGFloat, CGPoint, CGSize,
   CGVector and CGRect, and CoreGraphics re-exports them, so Swift code and
   interfaces can name them as CoreFoundation.CGRect. */
#ifndef __CERISE_CFCGTYPES__
#define __CERISE_CFCGTYPES__
#include <float.h>

#define CF_DEFINES_CG_TYPES 1

#if __has_attribute(objc_boxable)
#define CF_BOXABLE __attribute__((objc_boxable))
#else
#define CF_BOXABLE
#endif

/* CGFloat is double on 64-bit iOS and float on 32-bit (armv7). */
#if __LP64__
typedef double CGFloat;
#define CGFLOAT_TYPE double
#define CGFLOAT_IS_DOUBLE 1
#define CGFLOAT_MIN DBL_MIN
#define CGFLOAT_MAX DBL_MAX
#define CGFLOAT_EPSILON DBL_EPSILON
#else
typedef float CGFloat;
#define CGFLOAT_TYPE float
#define CGFLOAT_IS_DOUBLE 0
#define CGFLOAT_MIN FLT_MIN
#define CGFLOAT_MAX FLT_MAX
#define CGFLOAT_EPSILON FLT_EPSILON
#endif
#define CGFLOAT_DEFINED 1

struct CGPoint { CGFloat x; CGFloat y; };
typedef struct CF_BOXABLE CGPoint CGPoint;
struct CGSize { CGFloat width; CGFloat height; };
typedef struct CF_BOXABLE CGSize CGSize;
struct CGVector { CGFloat dx; CGFloat dy; };
typedef struct CF_BOXABLE CGVector CGVector;
struct CGRect { CGPoint origin; CGSize size; };
typedef struct CF_BOXABLE CGRect CGRect;
#endif
