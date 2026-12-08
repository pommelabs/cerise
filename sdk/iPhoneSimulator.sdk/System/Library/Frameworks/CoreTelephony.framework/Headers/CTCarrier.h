/* cerise: CTCarrier, information about a cellular service provider
   (deprecated: iOS 16 returns placeholder values). */
#import <Foundation/Foundation.h>
#import <CoreTelephony/CoreTelephonyDefines.h>
NS_ASSUME_NONNULL_BEGIN
API_DEPRECATED("No replacement", ios(4.0, 16.0))
API_AVAILABLE(ios(4.0))
@interface CTCarrier : NSObject
@property (nonatomic, readonly, retain, nullable) NSString *carrierName;
@property (nonatomic, readonly, retain, nullable) NSString *mobileCountryCode;
@property (nonatomic, readonly, retain, nullable) NSString *mobileNetworkCode;
@property (nonatomic, readonly, retain, nullable) NSString *isoCountryCode;
@property (nonatomic, readonly, assign) BOOL allowsVOIP;
@end
NS_ASSUME_NONNULL_END
