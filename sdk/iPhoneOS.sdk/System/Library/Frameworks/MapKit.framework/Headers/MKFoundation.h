/* cerise: MapKit's shared macros.
 *
 * Written from Apple's public MapKit documentation
 * (developer.apple.com/documentation/mapkit).
 */
#import <Foundation/Foundation.h>
#ifdef __cplusplus
#define MK_EXTERN extern "C" __attribute__((visibility("default")))
#else
#define MK_EXTERN extern __attribute__((visibility("default")))
#endif
