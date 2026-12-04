/* cerise: GKGameCenterViewController, the Game Center dashboard. */
#import <GameKit/GKLeaderboard.h>
NS_ASSUME_NONNULL_BEGIN
@protocol GKGameCenterControllerDelegate;

typedef NS_ENUM(NSInteger, GKGameCenterViewControllerState) {
    GKGameCenterViewControllerStateDefault = -1,
    GKGameCenterViewControllerStateLeaderboards = 0,
    GKGameCenterViewControllerStateAchievements = 1,
    GKGameCenterViewControllerStateChallenges = 2,
    GKGameCenterViewControllerStateLocalPlayerProfile = 3,
    GKGameCenterViewControllerStateDashboard = 4,
    GKGameCenterViewControllerStateLocalPlayerFriendsList = 5,
};

API_AVAILABLE(ios(6.0))
@interface GKGameCenterViewController : UINavigationController
- (instancetype)initWithState:(GKGameCenterViewControllerState)state API_AVAILABLE(ios(14.0));
- (instancetype)initWithLeaderboardID:(NSString *)leaderboardID
                          playerScope:(GKLeaderboardPlayerScope)playerScope
                            timeScope:(GKLeaderboardTimeScope)timeScope API_AVAILABLE(ios(14.0));
- (instancetype)initWithAchievementID:(NSString *)achievementID API_AVAILABLE(ios(14.0));
@property (nonatomic, weak, nullable) id<GKGameCenterControllerDelegate> gameCenterDelegate;
@property (nonatomic, assign) GKGameCenterViewControllerState viewState API_DEPRECATED("Use initWithState:", ios(6.0, 14.0));
@property (nonatomic, nullable, strong) NSString *leaderboardIdentifier API_DEPRECATED("Use initWithLeaderboardID:playerScope:timeScope:", ios(7.0, 14.0));
@property (nonatomic, assign) GKLeaderboardTimeScope leaderboardTimeScope API_DEPRECATED("Use initWithLeaderboardID:playerScope:timeScope:", ios(4.1, 14.0));
@end

@protocol GKGameCenterControllerDelegate <NSObject>
- (void)gameCenterViewControllerDidFinish:(GKGameCenterViewController *)gameCenterViewController API_AVAILABLE(ios(6.0));
@end
NS_ASSUME_NONNULL_END
