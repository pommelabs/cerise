/* cerise: CoreTelephony's common definitions. */
#import <Foundation/Foundation.h>
#define CORETELEPHONY_EXTERN extern __attribute__((visibility("default")))
#define CORETELEPHONY_CLASS_AVAILABLE(v) __attribute__((visibility("default"))) API_AVAILABLE(ios(v))
