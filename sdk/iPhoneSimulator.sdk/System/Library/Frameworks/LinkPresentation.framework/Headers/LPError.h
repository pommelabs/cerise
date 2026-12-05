/* cerise: the errors a metadata fetch can end with. */
#import <LinkPresentation/LPFoundation.h>
NS_ASSUME_NONNULL_BEGIN
LP_EXTERN NSErrorDomain const LPErrorDomain API_AVAILABLE(ios(13.0));
typedef NS_ERROR_ENUM(LPErrorDomain, LPErrorCode) {
    LPErrorUnknown = 1,
    LPErrorMetadataFetchFailed,
    LPErrorMetadataFetchCancelled,
    LPErrorMetadataFetchTimedOut,
    LPErrorMetadataFetchNotAllowed API_AVAILABLE(ios(16.4)),
} API_AVAILABLE(ios(13.0));
NS_ASSUME_NONNULL_END
