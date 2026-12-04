/* cerise: SKProduct and its discounts and subscription periods. */
#import <StoreKit/StoreKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSUInteger, SKProductPeriodUnit) {
    SKProductPeriodUnitDay,
    SKProductPeriodUnitWeek,
    SKProductPeriodUnitMonth,
    SKProductPeriodUnitYear,
} API_AVAILABLE(ios(11.2));

API_AVAILABLE(ios(11.2))
@interface SKProductSubscriptionPeriod : NSObject
@property (nonatomic, readonly) NSUInteger numberOfUnits;
@property (nonatomic, readonly) SKProductPeriodUnit unit;
@end

typedef NS_ENUM(NSUInteger, SKProductDiscountPaymentMode) {
    SKProductDiscountPaymentModePayAsYouGo,
    SKProductDiscountPaymentModePayUpFront,
    SKProductDiscountPaymentModeFreeTrial,
} API_AVAILABLE(ios(11.2));

typedef NS_ENUM(NSUInteger, SKProductDiscountType) {
    SKProductDiscountTypeIntroductory,
    SKProductDiscountTypeSubscription,
} API_AVAILABLE(ios(12.2));

API_AVAILABLE(ios(11.2))
@interface SKProductDiscount : NSObject
@property (nonatomic, readonly) NSDecimalNumber *price;
@property (nonatomic, readonly) NSLocale *priceLocale;
@property (nonatomic, readonly, nullable) NSString *identifier API_AVAILABLE(ios(12.2));
@property (nonatomic, readonly) SKProductSubscriptionPeriod *subscriptionPeriod;
@property (nonatomic, readonly) NSUInteger numberOfPeriods;
@property (nonatomic, readonly) SKProductDiscountPaymentMode paymentMode;
@property (nonatomic, readonly) SKProductDiscountType type API_AVAILABLE(ios(12.2));
@end

API_AVAILABLE(ios(3.0))
@interface SKProduct : NSObject
@property (nonatomic, readonly) NSString *localizedDescription;
@property (nonatomic, readonly) NSString *localizedTitle;
@property (nonatomic, readonly) NSDecimalNumber *price;
@property (nonatomic, readonly) NSLocale *priceLocale;
@property (nonatomic, readonly) NSString *productIdentifier;
@property (nonatomic, readonly) BOOL isDownloadable API_AVAILABLE(ios(6.0));
@property (nonatomic, readonly) BOOL isFamilyShareable API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly, nullable) SKProductSubscriptionPeriod *subscriptionPeriod API_AVAILABLE(ios(11.2));
@property (nonatomic, readonly, nullable) SKProductDiscount *introductoryPrice API_AVAILABLE(ios(11.2));
@property (nonatomic, readonly, nullable) NSString *subscriptionGroupIdentifier API_AVAILABLE(ios(12.0));
@property (nonatomic, readonly) NSArray<SKProductDiscount *> *discounts API_AVAILABLE(ios(12.2));
@end
NS_ASSUME_NONNULL_END
