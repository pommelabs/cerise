/* cerise: GLKit's base definitions. Written from Apple's GLKit
   documentation. */
#ifndef __GLKIT_BASE_H
#define __GLKIT_BASE_H
#include <TargetConditionals.h>
#include <Availability.h>
#include <os/availability.h>
#ifdef __cplusplus
#define GLK_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define GLK_EXTERN extern __attribute__((visibility("default")))
#endif
#define GLK_INLINE static __inline__
#define GLKIT_EXTERN GLK_EXTERN
#define GLK_API_AVAILABLE API_AVAILABLE(ios(5.0))
#endif
