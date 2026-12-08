/* cerise: NSUserActivity. */
#import <Foundation/NSObject.h>
@class NSArray<ObjectType>, NSDate, NSDictionary<KeyType, ObjectType>, NSError, NSInputStream, NSOutputStream, NSSet<ObjectType>, NSString, NSURL;
@protocol NSUserActivityDelegate;
NS_ASSUME_NONNULL_BEGIN
typedef NSString *NSUserActivityPersistentIdentifier NS_SWIFT_BRIDGED_TYPEDEF;
@interface NSUserActivity : NSObject
- (instancetype)initWithActivityType:(NSString *)activityType NS_DESIGNATED_INITIALIZER;
- (instancetype)init;
@property (readonly, copy) NSString *activityType;
@property (nullable, copy) NSString *title;
@property (nullable, copy) NSDictionary *userInfo;
- (void)addUserInfoEntriesFromDictionary:(NSDictionary *)otherDictionary;
@property (nullable, copy) NSSet<NSString *> *requiredUserInfoKeys;
@property BOOL needsSave;
@property (nullable, copy) NSURL *webpageURL;
@property (nullable, copy) NSURL *referrerURL API_AVAILABLE(ios(11.0));
@property (nullable, copy) NSDate *expirationDate;
@property (copy) NSSet<NSString *> *keywords;
@property BOOL supportsContinuationStreams;
@property (nullable, weak) id<NSUserActivityDelegate> delegate;
@property (nullable, copy) NSString *targetContentIdentifier API_AVAILABLE(ios(13.0));
- (void)becomeCurrent;
- (void)resignCurrent;
- (void)invalidate;
@property (getter=isEligibleForHandoff) BOOL eligibleForHandoff;
@property (getter=isEligibleForSearch) BOOL eligibleForSearch;
@property (getter=isEligibleForPublicIndexing) BOOL eligibleForPublicIndexing;
@property (getter=isEligibleForPrediction) BOOL eligibleForPrediction API_AVAILABLE(ios(12.0));
@property (copy, nullable) NSUserActivityPersistentIdentifier persistentIdentifier API_AVAILABLE(ios(12.0));
+ (void)deleteSavedUserActivitiesWithPersistentIdentifiers:(NSArray<NSUserActivityPersistentIdentifier> *)persistentIdentifiers completionHandler:(void (^)(void))handler API_AVAILABLE(ios(12.0));
+ (void)deleteAllSavedUserActivitiesWithCompletionHandler:(void (^)(void))handler API_AVAILABLE(ios(12.0));
@end
FOUNDATION_EXPORT NSString * const NSUserActivityTypeBrowsingWeb;
@protocol NSUserActivityDelegate <NSObject>
@optional
- (void)userActivityWillSave:(NSUserActivity *)userActivity;
- (void)userActivityWasContinued:(NSUserActivity *)userActivity;
@end
NS_ASSUME_NONNULL_END
