/* cerise: GKLocalPlayer, the player signed in to Game Center on the device. */
#import <GameKit/GKPlayer.h>
NS_ASSUME_NONNULL_BEGIN
@protocol GKLocalPlayerListener <NSObject>
@end

API_AVAILABLE(ios(4.1))
@interface GKLocalPlayer : GKPlayer
@property (class, readonly, nonnull) GKLocalPlayer *local API_AVAILABLE(ios(14.0));
+ (GKLocalPlayer *)localPlayer;
@property (nonatomic, readonly, getter=isAuthenticated) BOOL authenticated;
@property (nonatomic, readonly, getter=isUnderage) BOOL underage;
@property (nonatomic, readonly, getter=isMultiplayerGamingRestricted) BOOL multiplayerGamingRestricted API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly, getter=isPersonalizedCommunicationRestricted) BOOL personalizedCommunicationRestricted API_AVAILABLE(ios(14.0));
@property (nonatomic, nullable, copy) void (^authenticateHandler)(UIViewController *_Nullable viewController, NSError *_Nullable error) API_AVAILABLE(ios(6.0));
- (void)fetchItemsForIdentityVerificationSignature:(void (^_Nullable)(NSURL *_Nullable publicKeyURL, NSData *_Nullable signature, NSData *_Nullable salt, uint64_t timestamp, NSError *_Nullable error))completionHandler API_AVAILABLE(ios(13.5));
- (void)generateIdentityVerificationSignatureWithCompletionHandler:(void (^_Nullable)(NSURL *_Nullable publicKeyUrl, NSData *_Nullable signature, NSData *_Nullable salt, uint64_t timestamp, NSError *_Nullable error))completionHandler API_DEPRECATED("Use fetchItemsForIdentityVerificationSignature:", ios(7.0, 13.5));
- (void)loadFriendsAuthorizationStatus:(void (^)(NSInteger authorizationStatus, NSError *_Nullable error))completionHandler API_AVAILABLE(ios(14.5));
- (void)registerListener:(id<GKLocalPlayerListener>)listener API_AVAILABLE(ios(7.0));
- (void)unregisterListener:(id<GKLocalPlayerListener>)listener API_AVAILABLE(ios(7.0));
- (void)unregisterAllListeners API_AVAILABLE(ios(7.0));
@end

GK_EXTERN NSNotificationName const GKPlayerAuthenticationDidChangeNotificationName API_AVAILABLE(ios(4.1));
NS_ASSUME_NONNULL_END
