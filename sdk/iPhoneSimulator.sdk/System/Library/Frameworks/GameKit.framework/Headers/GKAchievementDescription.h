/* cerise: GKAchievementDescription, an achievement as App Store Connect defines it. */
#import <GameKit/GKDefines.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.1))
@interface GKAchievementDescription : NSObject <NSSecureCoding>
+ (void)loadAchievementDescriptionsWithCompletionHandler:(void (^_Nullable)(NSArray<GKAchievementDescription *> *_Nullable descriptions, NSError *_Nullable error))completionHandler;
@property (nonatomic, readonly, copy, nullable) NSString *identifier;
@property (nonatomic, readonly, copy, nullable) NSString *groupIdentifier API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly, copy) NSString *title;
@property (nonatomic, readonly, copy) NSString *achievedDescription;
@property (nonatomic, readonly, copy) NSString *unachievedDescription;
@property (nonatomic, readonly, assign) NSInteger maximumPoints;
@property (nonatomic, readonly, getter=isHidden) BOOL hidden;
@property (nonatomic, readonly, getter=isReplayable) BOOL replayable API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly, nullable) NSNumber *rarityPercent API_AVAILABLE(ios(17.0));
+ (UIImage *)incompleteAchievementImage;
+ (UIImage *)placeholderCompletedAchievementImage;
- (void)loadImageWithCompletionHandler:(void (^_Nullable)(UIImage *_Nullable image, NSError *_Nullable error))completionHandler;
@end
NS_ASSUME_NONNULL_END
