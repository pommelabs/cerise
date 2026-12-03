/* cerise: DeviceCheck's error codes. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
extern NSErrorDomain const DCErrorDomain API_AVAILABLE(ios(11.0));
typedef NS_ERROR_ENUM(DCErrorDomain, DCError) {
    DCErrorUnknownSystemFailure = 0,
    DCErrorFeatureUnsupported = 1,
    DCErrorInvalidInput = 2,
    DCErrorInvalidKey = 3,
    DCErrorServerUnavailable = 4,
} API_AVAILABLE(ios(11.0));
NS_ASSUME_NONNULL_END
