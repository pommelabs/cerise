/* cerise: WatchConnectivity's error codes. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
extern NSErrorDomain const WCErrorDomain API_AVAILABLE(ios(9.0));
typedef NS_ERROR_ENUM(WCErrorDomain, WCErrorCode) {
    WCErrorCodeGenericError = 7001,
    WCErrorCodeSessionNotSupported = 7002,
    WCErrorCodeSessionMissingDelegate = 7003,
    WCErrorCodeSessionNotActivated = 7004,
    WCErrorCodeDeviceNotPaired = 7005,
    WCErrorCodeWatchAppNotInstalled = 7006,
    WCErrorCodeNotReachable = 7007,
    WCErrorCodeInvalidParameter = 7008,
    WCErrorCodePayloadTooLarge = 7009,
    WCErrorCodePayloadUnsupportedTypes = 7010,
    WCErrorCodeMessageReplyFailed = 7011,
    WCErrorCodeMessageReplyTimedOut = 7012,
    WCErrorCodeFileAccessDenied = 7013,
    WCErrorCodeDeliveryFailed = 7014,
    WCErrorCodeInsufficientSpace = 7015,
    WCErrorCodeSessionInactive = 7016,
    WCErrorCodeTransferTimedOut = 7017,
    WCErrorCodeCompanionAppNotInstalled = 7018,
    WCErrorCodeWatchOnlyApp = 7019,
} API_AVAILABLE(ios(9.0));
NS_ASSUME_NONNULL_END
