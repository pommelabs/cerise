/* cerise: GKScore, the pre-iOS 14 way to report a leaderboard score. */
#import <GameKit/GKPlayer.h>
NS_ASSUME_NONNULL_BEGIN
API_DEPRECATED("Use GKLeaderboard's submitScore methods", ios(4.1, 14.0))
@interface GKScore : NSObject <NSSecureCoding>
- (instancetype)initWithLeaderboardIdentifier:(NSString *)identifier;
- (instancetype)initWithLeaderboardIdentifier:(NSString *)identifier player:(GKPlayer *)player API_AVAILABLE(ios(8.0));
@property (nonatomic, assign) int64_t value;
@property (nonatomic, readonly, nullable, copy) NSString *formattedValue;
@property (nonatomic, copy) NSString *leaderboardIdentifier;
@property (nonatomic, assign) uint64_t context;
@property (nonatomic, readonly, strong) NSDate *date;
@property (nonatomic, readonly, strong) GKPlayer *player;
@property (nonatomic, readonly, assign) NSInteger rank;
@property (nonatomic, assign) BOOL shouldSetDefaultLeaderboard;
+ (void)reportScores:(NSArray<GKScore *> *)scores withCompletionHandler:(void (^_Nullable)(NSError *_Nullable error))completionHandler;
@end
NS_ASSUME_NONNULL_END
