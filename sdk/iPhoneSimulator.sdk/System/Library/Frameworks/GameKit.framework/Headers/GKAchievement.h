/* cerise: GKAchievement, the local player's progress on an achievement. */
#import <GameKit/GKPlayer.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.1))
@interface GKAchievement : NSObject <NSSecureCoding>
+ (void)loadAchievementsWithCompletionHandler:(void (^_Nullable)(NSArray<GKAchievement *> *_Nullable achievements, NSError *_Nullable error))completionHandler;
+ (void)resetAchievementsWithCompletionHandler:(void (^_Nullable)(NSError *_Nullable error))completionHandler;
+ (void)reportAchievements:(NSArray<GKAchievement *> *)achievements withCompletionHandler:(void (^_Nullable)(NSError *_Nullable error))completionHandler API_AVAILABLE(ios(6.0));
- (instancetype)initWithIdentifier:(nullable NSString *)identifier;
- (instancetype)initWithIdentifier:(nullable NSString *)identifier player:(GKPlayer *)player API_AVAILABLE(ios(8.0));
@property (nonatomic, copy, nullable) NSString *identifier;
@property (nonatomic, assign) double percentComplete;
@property (nonatomic, readonly, getter=isCompleted) BOOL completed;
@property (nonatomic, copy, readonly) NSDate *lastReportedDate;
@property (nonatomic, assign) BOOL showsCompletionBanner API_AVAILABLE(ios(5.0));
@property (nonatomic, readonly, strong, nullable) GKPlayer *player API_AVAILABLE(ios(8.0));
@end
NS_ASSUME_NONNULL_END
