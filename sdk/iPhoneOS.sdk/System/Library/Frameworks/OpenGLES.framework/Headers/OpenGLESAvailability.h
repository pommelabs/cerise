/* cerise: OpenGL ES is deprecated on iOS since iOS 12. */
#ifndef __CERISE_OPENGLES_AVAILABILITY__
#define __CERISE_OPENGLES_AVAILABILITY__
#include <Availability.h>
#ifdef __cplusplus
#define EAGL_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define EAGL_EXTERN extern __attribute__((visibility("default")))
#endif
#define EAGL_EXTERN_CLASS __attribute__((visibility("default")))
#endif
