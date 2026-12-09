/* cerise: GKVoiceChatService, iPhone OS 3's voice chat between peers, and
 * its client protocol (deprecated since iOS 7).
 *
 * Written from Apple's public GameKit documentation
 * (developer.apple.com/documentation/gamekit/gkvoicechatservice).
 */
#import <GameKit/GKPublicConstants.h>
NS_ASSUME_NONNULL_BEGIN
@protocol GKVoiceChatClient;
GK_EXTERN NSString * const GKVoiceChatServiceErrorDomain API_DEPRECATED("Use GKVoiceChat", ios(3.0, 7.0));
API_DEPRECATED("Use GKVoiceChat", ios(3.0, 7.0))
@interface GKVoiceChatService : NSObject
+ (GKVoiceChatService *)defaultVoiceChatService;
+ (BOOL)isVoIPAllowed;
@property (nonatomic, assign, nullable) id<GKVoiceChatClient> client;
- (BOOL)startVoiceChatWithParticipantID:(NSString *)participantID error:(NSError **)error;
- (void)stopVoiceChatWithParticipantID:(NSString *)participantID;
- (BOOL)acceptCallID:(NSInteger)callID error:(NSError **)error;
- (void)denyCallID:(NSInteger)callID;
- (void)receivedRealTimeData:(NSData *)audio fromParticipantID:(NSString *)participantID;
- (void)receivedData:(NSData *)arbitraryData fromParticipantID:(NSString *)participantID;
@property (nonatomic, getter=isMicrophoneMuted) BOOL microphoneMuted;
@property (nonatomic, assign) float remoteParticipantVolume;
@property (nonatomic, assign) BOOL outputMeteringEnabled;
@property (nonatomic, assign) BOOL inputMeteringEnabled;
@property (nonatomic, readonly) float outputMeterLevel;
@property (nonatomic, readonly) float inputMeterLevel;
@end
API_DEPRECATED("Use GKVoiceChat", ios(3.0, 7.0))
@protocol GKVoiceChatClient <NSObject>
@required
- (void)voiceChatService:(GKVoiceChatService *)voiceChatService sendData:(NSData *)data toParticipantID:(NSString *)participantID;
- (NSString *)participantID;
@optional
- (void)voiceChatService:(GKVoiceChatService *)voiceChatService sendRealTimeData:(NSData *)data toParticipantID:(NSString *)participantID;
- (void)voiceChatService:(GKVoiceChatService *)voiceChatService didStartWithParticipantID:(NSString *)participantID;
- (void)voiceChatService:(GKVoiceChatService *)voiceChatService didNotStartWithParticipantID:(NSString *)participantID error:(nullable NSError *)error;
- (void)voiceChatService:(GKVoiceChatService *)voiceChatService didStopWithParticipantID:(NSString *)participantID error:(nullable NSError *)error;
- (void)voiceChatService:(GKVoiceChatService *)voiceChatService didReceiveInvitationFromParticipantID:(NSString *)participantID callID:(NSInteger)callID;
@end
NS_ASSUME_NONNULL_END
