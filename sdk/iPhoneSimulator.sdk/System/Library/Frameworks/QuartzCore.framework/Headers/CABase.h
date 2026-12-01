/* cerise: CABase. */
#ifndef CABASE_H
#define CABASE_H
#include <CoreFoundation/CoreFoundation.h>
#include <CoreGraphics/CoreGraphics.h>
#include <TargetConditionals.h>
#include <Availability.h>
#include <stdbool.h>
#ifdef __cplusplus
#define CA_EXTERN extern "C" __attribute__((visibility("default")))
#define CA_EXTERN_C_BEGIN extern "C" {
#define CA_EXTERN_C_END }
#else
#define CA_EXTERN extern __attribute__((visibility("default")))
#define CA_EXTERN_C_BEGIN
#define CA_EXTERN_C_END
#endif
#define CA_INLINE static inline
#define CA_HIDDEN __attribute__((visibility("hidden")))
#define CA_PURE __attribute__((pure))
#define CA_CONST __attribute__((const))
#define CA_WARN_UNUSED __attribute__((warn_unused_result))
#define CA_WARN_DEPRECATED 1
#define CA_DEPRECATED(...)
#define API_UNAVAILABLE_BEGIN(...)
#define API_UNAVAILABLE_END
#define CA_CANIMATE
#define CA_SWIFT_FLAG_ENUM __attribute__((flag_enum))
CA_EXTERN_C_BEGIN
CA_EXTERN CFTimeInterval CACurrentMediaTime(void);
CA_EXTERN_C_END
#endif
