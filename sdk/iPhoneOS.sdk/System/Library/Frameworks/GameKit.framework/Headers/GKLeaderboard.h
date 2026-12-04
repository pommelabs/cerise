/* cerise: GKLeaderboard and GKLeaderboardEntry (the iOS 14 leaderboard API). */
#import <GameKit/GKPlayer.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, GKLeaderboardTimeScope) {
    GKLeaderboardTimeScopeToday = 0,
    GKLeaderboardTimeScopeWeek,
    GKLeaderboardTimeScopeAllTime,
};
typedef NS_ENUM(NSInteger, GKLeaderboardPlayerScope) {
    GKLeaderboardPlayerScopeGlobal = 0,
    GKLeaderboardPlayerScopeFriendsOnly,
};
typedef NS_ENUM(NSInteger, GKLeaderboardType) {
    GKLeaderboardTypeClassic = 0,
    GKLeaderboardTypeRecurring = 1,
} API_AVAILABLE(ios(14.0));

@class GKLeaderboardEntry;

API_AVAILABLE(ios(4.1))
@interface GKLeaderboard : NSObject
@property (nonatomic, readonly, nullable, copy) NSString *title;
@property (nonatomic, readonly, nullable, copy) NSString *groupIdentifier API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly, copy) NSString *baseLeaderboardID API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly) GKLeaderboardType type API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly, nullable, copy) NSDate *startDate API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly, nullable, copy) NSDate *nextStartDate API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly) NSTimeInterval duration API_AVAILABLE(ios(14.0));
+ (void)loadLeaderboardsWithIDs:(nullable NSArray<NSString *> *)leaderboardIDs
              completionHandler:(void (^)(NSArray<GKLeaderboard *> *_Nullable leaderboards, NSError *_Nullable error))completionHandler API_AVAILABLE(ios(14.0));
+ (void)submitScore:(NSInteger)score
            context:(NSUInteger)context
             player:(GKPlayer *)player
     leaderboardIDs:(NSArray<NSString *> *)leaderboardIDs
  completionHandler:(void (^)(NSError *_Nullable error))completionHandler API_AVAILABLE(ios(14.0));
- (void)submitScore:(NSInteger)score
            context:(NSUInteger)context
             player:(GKPlayer *)player
  completionHandler:(void (^)(NSError *_Nullable error))completionHandler API_AVAILABLE(ios(14.0));
- (void)loadEntriesForPlayerScope:(GKLeaderboardPlayerScope)playerScope
                        timeScope:(GKLeaderboardTimeScope)timeScope
                            range:(NSRange)range
                completionHandler:(void (^)(GKLeaderboardEntry *_Nullable localPlayerEntry, NSArray<GKLeaderboardEntry *> *_Nullable entries, NSInteger totalPlayerCount, NSError *_Nullable error))completionHandler API_AVAILABLE(ios(14.0));
- (void)loadImageWithCompletionHandler:(void (^_Nullable)(UIImage *_Nullable image, NSError *_Nullable error))completionHandler API_AVAILABLE(ios(7.0));
@end

API_AVAILABLE(ios(14.0))
@interface GKLeaderboardEntry : NSObject
@property (nonatomic, readonly, strong) GKPlayer *player;
@property (nonatomic, readonly) NSInteger rank;
@property (nonatomic, readonly) NSInteger score;
@property (nonatomic, readonly, copy) NSString *formattedScore;
@property (nonatomic, readonly) NSUInteger context;
@property (nonatomic, readonly, copy) NSDate *date;
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
