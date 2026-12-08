/* cerise: CSSearchableItem. */
#import <CoreSpotlight/CSBase.h>
@class CSSearchableItemAttributeSet;
NS_ASSUME_NONNULL_BEGIN
CORESPOTLIGHT_EXPORT NSString * const CSSearchableItemActionType API_AVAILABLE(ios(9.0));
CORESPOTLIGHT_EXPORT NSString * const CSSearchableItemActivityIdentifier API_AVAILABLE(ios(9.0));
CORESPOTLIGHT_EXPORT NSString * const CSQueryContinuationActionType API_AVAILABLE(ios(10.0));
CORESPOTLIGHT_EXPORT NSString * const CSSearchQueryString API_AVAILABLE(ios(10.0));
API_AVAILABLE(ios(9.0))
@interface CSSearchableItem : NSObject <NSSecureCoding, NSCopying>
- (instancetype)initWithUniqueIdentifier:(nullable NSString *)uniqueIdentifier
                        domainIdentifier:(nullable NSString *)domainIdentifier
                            attributeSet:(CSSearchableItemAttributeSet *)attributeSet;
@property (copy) NSString *uniqueIdentifier;
@property (nullable, copy) NSString *domainIdentifier;
@property (copy, null_resettable) NSDate *expirationDate;
@property (strong) CSSearchableItemAttributeSet *attributeSet;
@end
NS_ASSUME_NONNULL_END
