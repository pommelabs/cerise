/* cerise: GKSession, iPhone OS 3's peer-to-peer session over Bluetooth
 * and Wi-Fi, and its delegate (deprecated since iOS 7).
 *
 * Written from Apple's public GameKit documentation
 * (developer.apple.com/documentation/gamekit/gksession and
 * gksessiondelegate).
 */
#import <GameKit/GKPublicConstants.h>
NS_ASSUME_NONNULL_BEGIN
@protocol GKSessionDelegate;
API_DEPRECATED("Use MCSession from the MultipeerConnectivity framework instead", ios(3.0, 7.0))
@interface GKSession : NSObject
- (nullable instancetype)initWithSessionID:(nullable NSString *)sessionID displayName:(nullable NSString *)name sessionMode:(GKSessionMode)mode;
@property (nullable, assign) id<GKSessionDelegate> delegate;
@property (readonly, nullable) NSString *sessionID;
@property (readonly, nullable) NSString *displayName;
@property (readonly) GKSessionMode sessionMode;
@property (readonly, nullable) NSString *peerID;
@property (getter=isAvailable) BOOL available;
@property (assign) NSTimeInterval disconnectTimeout;
- (nullable NSString *)displayNameForPeer:(NSString *)peerID;
- (BOOL)sendData:(NSData *)data toPeers:(NSArray *)peers withDataMode:(GKSendDataMode)mode error:(NSError **)error;
- (BOOL)sendDataToAllPeers:(NSData *)data withDataMode:(GKSendDataMode)mode error:(NSError **)error;
- (void)setDataReceiveHandler:(nullable id)handler withContext:(nullable void *)context;
- (void)connectToPeer:(NSString *)peerID withTimeout:(NSTimeInterval)timeout;
- (void)cancelConnectToPeer:(NSString *)peerID;
- (BOOL)acceptConnectionFromPeer:(NSString *)peerID error:(NSError **)error;
- (void)denyConnectionFromPeer:(NSString *)peerID;
- (void)disconnectPeerFromAllPeers:(NSString *)peerID;
- (void)disconnectFromAllPeers;
- (nullable NSArray *)peersWithConnectionState:(GKPeerConnectionState)state;
@end
API_DEPRECATED("Use MCSessionDelegate from the MultipeerConnectivity framework instead", ios(3.0, 7.0))
@protocol GKSessionDelegate <NSObject>
@optional
- (void)session:(GKSession *)session peer:(NSString *)peerID didChangeState:(GKPeerConnectionState)state;
- (void)session:(GKSession *)session didReceiveConnectionRequestFromPeer:(NSString *)peerID;
- (void)session:(GKSession *)session connectionWithPeerFailed:(NSString *)peerID withError:(NSError *)error;
- (void)session:(GKSession *)session didFailWithError:(NSError *)error;
@end
NS_ASSUME_NONNULL_END
