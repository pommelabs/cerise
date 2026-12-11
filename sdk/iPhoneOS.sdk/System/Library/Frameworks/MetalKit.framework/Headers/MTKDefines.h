/* cerise: MetalKit's declaration macros. */
#ifndef __CERISE_MTKDEFINES__
#define __CERISE_MTKDEFINES__
#import <Foundation/Foundation.h>
#ifdef __cplusplus
#define MTK_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define MTK_EXTERN extern __attribute__((visibility("default")))
#endif
#define MTK_EXPORT __attribute__((visibility("default")))
#endif
