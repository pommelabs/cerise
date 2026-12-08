/* cerise: GKScore, the pre-iOS 14 way to report a leaderboard score. */
#import <GameKit/GKPlayer.h>
NS_ASSUME_NONNULL_BEGIN
API_DEPRECATED("Use GKLeaderboard's submitScore methods", ios(4.1, 14.0))
API_AVAILABLE(ios(4.1))
@interface GKScore : NSObject <NSSecureCoding>
- (instancetype)initWithLeaderboardIdentifier:(NSString *)identifier;
- (instancetype)initWithLeaderboardIdentifier:(NSString *)identifier player:(GKPlayer *)player API_AVAILABLE(ios(8.0));
@property (nonatomic, assign) int64_t value;
@property (nonatomic, readonly, nullable, copy) NSString *formattedValue;
@property (nonatomic, copy) NSString *leaderboardIdentifier API_AVAILABLE(ios(7.0));
@property (nonatomic, assign) uint64_t context API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly, strong) NSDate *date;
@property (nonatomic, readonly, strong) GKPlayer *player API_AVAILABLE(ios(8.0));
@property (nonatomic, readonly, assign) NSInteger rank;
@property (nonatomic, assign) BOOL shouldSetDefaultLeaderboard API_AVAILABLE(ios(5.0));
+ (void)reportScores:(NSArray<GKScore *> *)scores withCompletionHandler:(void (^_Nullable)(NSError *_Nullable error))completionHandler API_AVAILABLE(ios(6.0));
@end
NS_ASSUME_NONNULL_END
