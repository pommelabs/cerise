/* cerise: CMBase. */
#ifndef CMBASE_H
#define CMBASE_H
#include <CoreFoundation/CoreFoundation.h>
#include <TargetConditionals.h>
#include <Availability.h>
#include <stdint.h>
#ifdef __cplusplus
#define CM_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define CM_EXPORT extern __attribute__((visibility("default")))
#endif
#define CM_INLINE static inline
#endif
