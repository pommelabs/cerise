/* cerise: WCSession, the link between an iOS app and its watchOS app. */
#import <Foundation/Foundation.h>
#import <WatchConnectivity/WCSessionFile.h>
#import <WatchConnectivity/WCSessionUserInfoTransfer.h>
NS_ASSUME_NONNULL_BEGIN
@protocol WCSessionDelegate;
typedef NS_ENUM(NSInteger, WCSessionActivationState) {
    WCSessionActivationStateNotActivated = 0,
    WCSessionActivationStateInactive = 1,
    WCSessionActivationStateActivated = 2,
} API_AVAILABLE(ios(9.3));
API_AVAILABLE(ios(9.0))
@interface WCSession : NSObject
+ (BOOL)isSupported;
@property (class, nonatomic, readonly) WCSession *defaultSession NS_SWIFT_NAME(default);
@property (nonatomic, weak, nullable) id<WCSessionDelegate> delegate;
- (void)activateSession;
@property (nonatomic, readonly) WCSessionActivationState activationState API_AVAILABLE(ios(9.3));
@property (nonatomic, readonly) BOOL hasContentPending API_AVAILABLE(ios(10.0));
@property (nonatomic, readonly, getter=isPaired) BOOL paired;
@property (nonatomic, readonly, getter=isWatchAppInstalled) BOOL watchAppInstalled;
@property (nonatomic, readonly, getter=isComplicationEnabled) BOOL complicationEnabled;
@property (nonatomic, readonly) NSUInteger remainingComplicationUserInfoTransfers API_AVAILABLE(ios(10.0));
@property (nonatomic, readonly, nullable) NSURL *watchDirectoryURL;
@property (nonatomic, readonly, getter=isReachable) BOOL reachable;
- (void)sendMessage:(NSDictionary<NSString *, id> *)message replyHandler:(nullable void (^)(NSDictionary<NSString *, id> *replyMessage))replyHandler errorHandler:(nullable void (^)(NSError *error))errorHandler;
- (void)sendMessageData:(NSData *)data replyHandler:(nullable void (^)(NSData *replyMessageData))replyHandler errorHandler:(nullable void (^)(NSError *error))errorHandler;
@property (nonatomic, readonly, copy) NSDictionary<NSString *, id> *applicationContext;
- (BOOL)updateApplicationContext:(NSDictionary<NSString *, id> *)applicationContext error:(NSError **)error;
@property (nonatomic, readonly, copy) NSDictionary<NSString *, id> *receivedApplicationContext;
- (WCSessionUserInfoTransfer *)transferUserInfo:(NSDictionary<NSString *, id> *)userInfo;
- (WCSessionUserInfoTransfer *)transferCurrentComplicationUserInfo:(NSDictionary<NSString *, id> *)userInfo;
@property (nonatomic, readonly, copy) NSArray<WCSessionUserInfoTransfer *> *outstandingUserInfoTransfers;
- (WCSessionFileTransfer *)transferFile:(NSURL *)file metadata:(nullable NSDictionary<NSString *, id> *)metadata;
@property (nonatomic, readonly, copy) NSArray<WCSessionFileTransfer *> *outstandingFileTransfers;
@end
API_AVAILABLE(ios(9.0))
@protocol WCSessionDelegate <NSObject>
- (void)session:(WCSession *)session activationDidCompleteWithState:(WCSessionActivationState)activationState error:(nullable NSError *)error API_AVAILABLE(ios(9.3));
- (void)sessionDidBecomeInactive:(WCSession *)session;
- (void)sessionDidDeactivate:(WCSession *)session;
@optional
- (void)sessionWatchStateDidChange:(WCSession *)session;
- (void)sessionReachabilityDidChange:(WCSession *)session;
- (void)session:(WCSession *)session didReceiveMessage:(NSDictionary<NSString *, id> *)message;
- (void)session:(WCSession *)session didReceiveMessage:(NSDictionary<NSString *, id> *)message replyHandler:(void (^)(NSDictionary<NSString *, id> *replyMessage))replyHandler;
- (void)session:(WCSession *)session didReceiveMessageData:(NSData *)messageData;
- (void)session:(WCSession *)session didReceiveMessageData:(NSData *)messageData replyHandler:(void (^)(NSData *replyMessageData))replyHandler;
- (void)session:(WCSession *)session didReceiveApplicationContext:(NSDictionary<NSString *, id> *)applicationContext;
- (void)session:(WCSession *)session didFinishUserInfoTransfer:(WCSessionUserInfoTransfer *)userInfoTransfer error:(nullable NSError *)error;
- (void)session:(WCSession *)session didReceiveUserInfo:(NSDictionary<NSString *, id> *)userInfo;
- (void)session:(WCSession *)session didFinishFileTransfer:(WCSessionFileTransfer *)fileTransfer error:(nullable NSError *)error;
- (void)session:(WCSession *)session didReceiveFile:(WCSessionFile *)file;
@end
NS_ASSUME_NONNULL_END
