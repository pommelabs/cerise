/* cerise: CSSearchableIndex. */
#import <CoreSpotlight/CSBase.h>
@class CSSearchableItem;
NS_ASSUME_NONNULL_BEGIN
CORESPOTLIGHT_EXPORT NSString * const CSIndexErrorDomain API_AVAILABLE(ios(9.0));
typedef NS_ERROR_ENUM(CSIndexErrorDomain, CSIndexErrorCode) {
  CSIndexErrorCodeUnknownError = -1,
  CSIndexErrorCodeIndexUnavailableError = -1000,
  CSIndexErrorCodeInvalidItemError = -1001,
  CSIndexErrorCodeInvalidClientStateError = -1002,
  CSIndexErrorCodeRemoteConnectionError = -1003,
  CSIndexErrorCodeQuotaExceeded = -1004,
  CSIndexErrorCodeIndexingUnsupported = -1005,
};
API_AVAILABLE(ios(9.0))
@interface CSSearchableIndex : NSObject
+ (BOOL)isIndexingAvailable;
+ (instancetype)defaultSearchableIndex NS_SWIFT_NAME(default());
- (instancetype)initWithName:(NSString *)name;
- (void)indexSearchableItems:(NSArray<CSSearchableItem *> *)items
           completionHandler:(void (^ _Nullable)(NSError * _Nullable error))completionHandler;
- (void)deleteSearchableItemsWithIdentifiers:(NSArray<NSString *> *)identifiers
                           completionHandler:(void (^ _Nullable)(NSError * _Nullable error))completionHandler;
- (void)deleteSearchableItemsWithDomainIdentifiers:(NSArray<NSString *> *)domainIdentifiers
                                 completionHandler:(void (^ _Nullable)(NSError * _Nullable error))completionHandler;
- (void)deleteAllSearchableItemsWithCompletionHandler:(void (^ _Nullable)(NSError * _Nullable error))completionHandler;
@end
NS_ASSUME_NONNULL_END
