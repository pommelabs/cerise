/* cerise: CVBase. */
#ifndef CVBASE_H
#define CVBASE_H
#include <CoreFoundation/CoreFoundation.h>
#include <TargetConditionals.h>
#include <Availability.h>
#include <stdint.h>
#ifdef __cplusplus
#define CV_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define CV_EXPORT extern __attribute__((visibility("default")))
#endif
#define CV_INLINE static inline
#define CV_BRIDGED_TYPE(T) CF_BRIDGED_TYPE(T)
#define CV_RELEASES_ARGUMENT CF_RELEASES_ARGUMENT
#define CV_RETURNS_RETAINED_PARAMETER CF_RETURNS_RETAINED
/* Flag words passed to many CoreVideo calls; no flags are defined yet. */
typedef uint64_t CVOptionFlags;
#endif
