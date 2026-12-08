/* cerise: GKBasePlayer and GKPlayer, a Game Center player. */
#import <GameKit/GKDefines.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface GKBasePlayer : NSObject
@property (nonatomic, readonly, nullable, copy) NSString *displayName;
@end

typedef NS_ENUM(NSInteger, GKPhotoSize) {
    GKPhotoSizeSmall = 0,
    GKPhotoSizeNormal,
};

API_AVAILABLE(ios(4.1))
@interface GKPlayer : GKBasePlayer
@property (nonatomic, readonly, copy) NSString *gamePlayerID API_AVAILABLE(ios(12.4));
@property (nonatomic, readonly, copy) NSString *teamPlayerID API_AVAILABLE(ios(12.4));
@property (nonatomic, readonly, copy) NSString *playerID API_DEPRECATED("Use gamePlayerID or teamPlayerID", ios(4.1, 13.0));
@property (nonatomic, readonly, copy) NSString *alias;
@property (nonatomic, readonly) BOOL scopedIDsArePersistent API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly) BOOL isInvitable API_AVAILABLE(ios(18.0));
+ (instancetype)anonymousGuestPlayerWithIdentifier:(NSString *)guestIdentifier API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly, nullable) NSString *guestIdentifier API_AVAILABLE(ios(9.0));
- (void)loadPhotoForSize:(GKPhotoSize)size withCompletionHandler:(void (^_Nullable)(UIImage *_Nullable photo, NSError *_Nullable error))completionHandler API_AVAILABLE(ios(5.0));
@end

GK_EXTERN NSNotificationName const GKPlayerDidChangeNotificationName API_AVAILABLE(ios(4.0));
NS_ASSUME_NONNULL_END
