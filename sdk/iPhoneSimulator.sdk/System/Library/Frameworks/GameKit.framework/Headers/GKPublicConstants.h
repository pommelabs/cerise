/* cerise: the peer-to-peer constants of GameKit's sessions (iPhone OS 3;
 * deprecated since iOS 7).
 *
 * Written from Apple's public GameKit documentation
 * (developer.apple.com/documentation/gamekit/gksession).
 */
#import <Foundation/Foundation.h>
#import <GameKit/GKDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(int, GKSessionMode) {
	GKSessionModeServer,
	GKSessionModeClient,
	GKSessionModePeer,
} API_DEPRECATED("Use MultipeerConnectivity", ios(3.0, 7.0));
typedef NS_ENUM(int, GKSendDataMode) {
	GKSendDataReliable,
	GKSendDataUnreliable,
} API_DEPRECATED("Use MultipeerConnectivity", ios(3.0, 7.0));
typedef NS_ENUM(int, GKPeerConnectionState) {
	GKPeerStateAvailable,
	GKPeerStateUnavailable,
	GKPeerStateConnected,
	GKPeerStateDisconnected,
	GKPeerStateConnecting,
	GKPeerStateConnectedRelay,
} API_DEPRECATED("Use MultipeerConnectivity", ios(3.0, 7.0));
GK_EXTERN NSString * const GKSessionErrorDomain API_DEPRECATED("Use MultipeerConnectivity", ios(3.0, 7.0));
typedef NS_ENUM(int, GKSessionError) {
	GKSessionInvalidParameterError = 30500,
	GKSessionPeerNotFoundError = 30501,
	GKSessionDeclinedError = 30502,
	GKSessionTimedOutError = 30503,
	GKSessionCancelledError = 30504,
	GKSessionConnectionFailedError = 30505,
	GKSessionConnectionClosedError = 30506,
	GKSessionDataTooBigError = 30507,
	GKSessionNotConnectedError = 30508,
	GKSessionCannotEnableError = 30509,
	GKSessionInProgressError = 30510,
	GKSessionConnectivityError = 30201,
	GKSessionTransportError = 30202,
	GKSessionInternalError = 30203,
	GKSessionUnknownError = 30204,
	GKSessionSystemError = 30205,
} API_DEPRECATED("Use MultipeerConnectivity", ios(3.0, 7.0));
NS_ASSUME_NONNULL_END
