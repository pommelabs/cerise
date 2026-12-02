/* cerise: GameController's declaration macro. */
#ifndef __CERISE_GCEXTERN__
#define __CERISE_GCEXTERN__
#import <Foundation/Foundation.h>
#ifdef __cplusplus
#define GAMECONTROLLER_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define GAMECONTROLLER_EXTERN extern __attribute__((visibility("default")))
#endif
#endif
