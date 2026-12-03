/* cerise: CSSearchableItem. */
#import <CoreSpotlight/CSBase.h>
@class CSSearchableItemAttributeSet;
NS_ASSUME_NONNULL_BEGIN
CORESPOTLIGHT_EXPORT NSString * const CSSearchableItemActionType;
CORESPOTLIGHT_EXPORT NSString * const CSSearchableItemActivityIdentifier;
CORESPOTLIGHT_EXPORT NSString * const CSQueryContinuationActionType;
CORESPOTLIGHT_EXPORT NSString * const CSSearchQueryString;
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
