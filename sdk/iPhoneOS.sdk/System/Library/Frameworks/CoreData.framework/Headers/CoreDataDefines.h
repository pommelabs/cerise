/* cerise: Core Data's shared macros and version number.
 *
 * Written from Apple's public Core Data documentation
 * (developer.apple.com/documentation/coredata).
 */
#import <Foundation/Foundation.h>
#ifdef __cplusplus
#define COREDATA_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define COREDATA_EXTERN extern __attribute__((visibility("default")))
#endif
COREDATA_EXTERN double NSCoreDataVersionNumber;
