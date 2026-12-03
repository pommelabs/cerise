/* cerise: PKPaymentSummaryItem, a line on the payment sheet, and the
   recurring kind used for subscriptions. */
#import <Foundation/Foundation.h>
#import <PassKit/PKConstants.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSUInteger, PKPaymentSummaryItemType) {
    PKPaymentSummaryItemTypeFinal,
    PKPaymentSummaryItemTypePending,
} API_AVAILABLE(ios(9.0));
PK_EXTERN API_AVAILABLE(ios(8.0))
@interface PKPaymentSummaryItem : NSObject
+ (instancetype)summaryItemWithLabel:(NSString *)label amount:(NSDecimalNumber *)amount;
+ (instancetype)summaryItemWithLabel:(NSString *)label amount:(NSDecimalNumber *)amount type:(PKPaymentSummaryItemType)type API_AVAILABLE(ios(9.0));
@property (nonatomic, copy) NSDecimalNumber *amount;
@property (nonatomic, copy) NSString *label;
@property (nonatomic, assign) PKPaymentSummaryItemType type API_AVAILABLE(ios(9.0));
@end
PK_EXTERN API_AVAILABLE(ios(15.0))
@interface PKRecurringPaymentSummaryItem : PKPaymentSummaryItem
@property (nonatomic, copy, nullable) NSDate *startDate;
@property (nonatomic, assign) NSCalendarUnit intervalUnit;
@property (nonatomic, assign) NSInteger intervalCount;
@property (nonatomic, copy, nullable) NSDate *endDate;
@end
NS_ASSUME_NONNULL_END
