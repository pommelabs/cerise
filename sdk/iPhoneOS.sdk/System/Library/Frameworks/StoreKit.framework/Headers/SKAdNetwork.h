/* cerise: SKAdNetwork, install attribution and postback conversion values.
   Written from Apple's public StoreKit documentation. */
#import <Foundation/Foundation.h>
#import <StoreKit/StoreKitDefines.h>
NS_ASSUME_NONNULL_BEGIN

typedef NSString *SKAdNetworkCoarseConversionValue NS_TYPED_ENUM NS_SWIFT_NAME(SKAdNetwork.CoarseConversionValue) API_AVAILABLE(ios(16.1));
SK_EXTERN SKAdNetworkCoarseConversionValue const SKAdNetworkCoarseConversionValueHigh NS_SWIFT_NAME(high) API_AVAILABLE(ios(16.1));
SK_EXTERN SKAdNetworkCoarseConversionValue const SKAdNetworkCoarseConversionValueMedium NS_SWIFT_NAME(medium) API_AVAILABLE(ios(16.1));
SK_EXTERN SKAdNetworkCoarseConversionValue const SKAdNetworkCoarseConversionValueLow NS_SWIFT_NAME(low) API_AVAILABLE(ios(16.1));

API_AVAILABLE(ios(11.3))
@interface SKAdNetwork : NSObject
+ (void)registerAppForAdNetworkAttribution API_DEPRECATED("Use updatePostbackConversionValue:completionHandler: instead", ios(11.3, 15.4));
+ (void)updateConversionValue:(NSInteger)conversionValue API_DEPRECATED("Use updatePostbackConversionValue:completionHandler: instead", ios(14.0, 15.4)) API_AVAILABLE(ios(14.0));
+ (void)updatePostbackConversionValue:(NSInteger)conversionValue completionHandler:(nullable void (^)(NSError *_Nullable error))completion API_AVAILABLE(ios(15.4));
+ (void)updatePostbackConversionValue:(NSInteger)fineValue coarseValue:(SKAdNetworkCoarseConversionValue)coarseValue completionHandler:(nullable void (^)(NSError *_Nullable error))completion API_AVAILABLE(ios(16.1));
+ (void)updatePostbackConversionValue:(NSInteger)fineValue coarseValue:(SKAdNetworkCoarseConversionValue)coarseValue lockWindow:(BOOL)lockWindow completionHandler:(nullable void (^)(NSError *_Nullable error))completion API_AVAILABLE(ios(16.1));
@end

NS_ASSUME_NONNULL_END
