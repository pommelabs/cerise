/* cerise: NSURLError. */
#import <Foundation/NSObjCRuntime.h>
#import <Foundation/NSError.h>
#include <CFNetwork/CFNetwork.h>
NS_ASSUME_NONNULL_BEGIN
FOUNDATION_EXPORT NSErrorDomain const NSURLErrorDomain;
FOUNDATION_EXPORT NSString * const NSURLErrorFailingURLErrorKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSString * const NSURLErrorFailingURLStringErrorKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSString * const NSErrorFailingURLStringKey;
FOUNDATION_EXPORT NSString * const NSURLErrorFailingURLPeerTrustErrorKey API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSString * const NSURLErrorBackgroundTaskCancelledReasonKey API_AVAILABLE(ios(8.0));
FOUNDATION_EXPORT NSString * const NSURLErrorNetworkUnavailableReasonKey API_AVAILABLE(ios(13.0));
typedef NS_ENUM(NSInteger, NSURLErrorNetworkUnavailableReason) {
    NSURLErrorNetworkUnavailableReasonCellular = 0,
    NSURLErrorNetworkUnavailableReasonExpensive = 1,
    NSURLErrorNetworkUnavailableReasonConstrained = 2,
};
NS_ENUM(NSInteger) {
    NSURLErrorAppTransportSecurityRequiresSecureConnection = -1022,
    NSURLErrorBackgroundSessionInUseByAnotherProcess = -996,
    NSURLErrorBackgroundSessionRequiresSharedContainer = -995,
    NSURLErrorBackgroundSessionWasDisconnected = -997,
    NSURLErrorBadServerResponse = -1011,
    NSURLErrorBadURL = -1000,
    NSURLErrorCallIsActive = -1019,
    NSURLErrorCancelled = -999,
    NSURLErrorCannotCloseFile = -3002,
    NSURLErrorCannotConnectToHost = -1004,
    NSURLErrorCannotCreateFile = -3000,
    NSURLErrorCannotDecodeContentData = -1016,
    NSURLErrorCannotDecodeRawData = -1015,
    NSURLErrorCannotFindHost = -1003,
    NSURLErrorCannotLoadFromNetwork = -2000,
    NSURLErrorCannotMoveFile = -3005,
    NSURLErrorCannotOpenFile = -3001,
    NSURLErrorCannotParseResponse = -1017,
    NSURLErrorCannotRemoveFile = -3004,
    NSURLErrorCannotWriteToFile = -3003,
    NSURLErrorClientCertificateRejected = -1205,
    NSURLErrorClientCertificateRequired = -1206,
    NSURLErrorDNSLookupFailed = -1006,
    NSURLErrorDataLengthExceedsMaximum = -1103,
    NSURLErrorDataNotAllowed = -1020,
    NSURLErrorDownloadDecodingFailedMidStream = -3006,
    NSURLErrorDownloadDecodingFailedToComplete = -3007,
    NSURLErrorFileDoesNotExist = -1100,
    NSURLErrorFileIsDirectory = -1101,
    NSURLErrorHTTPTooManyRedirects = -1007,
    NSURLErrorInternationalRoamingOff = -1018,
    NSURLErrorNetworkConnectionLost = -1005,
    NSURLErrorNoPermissionsToReadFile = -1102,
    NSURLErrorNotConnectedToInternet = -1009,
    NSURLErrorRedirectToNonExistentLocation = -1010,
    NSURLErrorRequestBodyStreamExhausted = -1021,
    NSURLErrorResourceUnavailable = -1008,
    NSURLErrorSecureConnectionFailed = -1200,
    NSURLErrorServerCertificateHasBadDate = -1201,
    NSURLErrorServerCertificateHasUnknownRoot = -1203,
    NSURLErrorServerCertificateNotYetValid = -1204,
    NSURLErrorServerCertificateUntrusted = -1202,
    NSURLErrorTimedOut = -1001,
    NSURLErrorUnknown = -1,
    NSURLErrorUnsupportedURL = -1002,
    NSURLErrorUserAuthenticationRequired = -1013,
    NSURLErrorUserCancelledAuthentication = -1012,
    NSURLErrorZeroByteResource = -1014,
};
NS_ASSUME_NONNULL_END
