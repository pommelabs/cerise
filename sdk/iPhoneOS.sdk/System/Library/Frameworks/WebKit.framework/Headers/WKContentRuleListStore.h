/* cerise: WKContentRuleListStore, where compiled content rule lists are
   kept. */
#import <WebKit/WKContentRuleList.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(11.0))
@interface WKContentRuleListStore : NSObject
+ (nullable instancetype)defaultStore;
+ (nullable instancetype)storeWithURL:(NSURL *)url;
- (void)compileContentRuleListForIdentifier:(nullable NSString *)identifier encodedContentRuleList:(nullable NSString *)encodedContentRuleList completionHandler:(WK_SWIFT_UI_ACTOR void (^)(WKContentRuleList * _Nullable, NSError * _Nullable))completionHandler;
- (void)lookUpContentRuleListForIdentifier:(nullable NSString *)identifier completionHandler:(WK_SWIFT_UI_ACTOR void (^)(WKContentRuleList * _Nullable, NSError * _Nullable))completionHandler;
- (void)removeContentRuleListForIdentifier:(nullable NSString *)identifier completionHandler:(WK_SWIFT_UI_ACTOR void (^)(NSError * _Nullable))completionHandler;
- (void)getAvailableContentRuleListIdentifiers:(WK_SWIFT_UI_ACTOR void (^)(NSArray<NSString *> * _Nullable))completionHandler;
@end
NS_ASSUME_NONNULL_END
