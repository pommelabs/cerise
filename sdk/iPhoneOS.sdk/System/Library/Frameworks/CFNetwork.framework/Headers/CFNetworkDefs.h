/* cerise: CFNetworkDefs. */
#ifndef _CERISE_CFNETWORKDEFS_H_
#define _CERISE_CFNETWORKDEFS_H_
#include <CoreFoundation/CoreFoundation.h>
#ifdef __cplusplus
#define CFN_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define CFN_EXPORT extern __attribute__((visibility("default")))
#endif
#endif
