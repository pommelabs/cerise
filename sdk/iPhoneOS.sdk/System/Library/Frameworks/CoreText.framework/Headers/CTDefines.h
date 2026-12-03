/* cerise: Core Text's declaration macros. */
#ifndef __CERISE_CTDEFINES__
#define __CERISE_CTDEFINES__
#include <CoreFoundation/CoreFoundation.h>
#include <CoreGraphics/CoreGraphics.h>
#ifdef __cplusplus
#define CT_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define CT_EXPORT extern __attribute__((visibility("default")))
#endif
#endif
