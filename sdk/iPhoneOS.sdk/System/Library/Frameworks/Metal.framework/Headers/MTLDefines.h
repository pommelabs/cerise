/* cerise: Metal's declaration macros. */
#ifndef __CERISE_MTLDEFINES__
#define __CERISE_MTLDEFINES__
#import <Foundation/Foundation.h>
#ifdef __cplusplus
#define MTL_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define MTL_EXTERN extern __attribute__((visibility("default")))
#endif
#define MTL_EXPORT __attribute__((visibility("default")))
#endif
