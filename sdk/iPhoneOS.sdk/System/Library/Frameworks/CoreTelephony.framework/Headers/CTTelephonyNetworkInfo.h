/* cerise: CTTelephonyNetworkInfo, the cellular radio technology in use
   and the carriers of the device's services. */
#import <Foundation/Foundation.h>
#import <CoreTelephony/CoreTelephonyDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class CTCarrier;
@protocol CTTelephonyNetworkInfoDelegate;
CORETELEPHONY_EXTERN NSString *const CTServiceRadioAccessTechnologyDidChangeNotification API_AVAILABLE(ios(12.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyDidChangeNotification API_DEPRECATED_WITH_REPLACEMENT("CTServiceRadioAccessTechnologyDidChangeNotification", ios(7.0, 12.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyGPRS API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyEdge API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyWCDMA API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyHSDPA API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyHSUPA API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyCDMA1x API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyCDMAEVDORev0 API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyCDMAEVDORevA API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyCDMAEVDORevB API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyeHRPD API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyLTE API_AVAILABLE(ios(7.0));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyNRNSA API_AVAILABLE(ios(14.1));
CORETELEPHONY_EXTERN NSString *const CTRadioAccessTechnologyNR API_AVAILABLE(ios(14.1));
API_AVAILABLE(ios(13.0))
@protocol CTTelephonyNetworkInfoDelegate <NSObject>
@optional
- (void)dataServiceIdentifierDidChange:(NSString *)identifier;
@end
API_AVAILABLE(ios(4.0))
@interface CTTelephonyNetworkInfo : NSObject
@property (readonly, retain, nullable) NSString *dataServiceIdentifier API_AVAILABLE(ios(13.0));
@property (nonatomic, weak, nullable) id<CTTelephonyNetworkInfoDelegate> delegate API_AVAILABLE(ios(13.0));
@property (readonly, retain, nullable) NSDictionary<NSString *, NSString *> *serviceCurrentRadioAccessTechnology API_AVAILABLE(ios(12.0));
@property (readonly, retain, nullable) NSString *currentRadioAccessTechnology API_DEPRECATED_WITH_REPLACEMENT("serviceCurrentRadioAccessTechnology", ios(7.0, 12.0));
@property (readonly, retain, nullable) NSDictionary<NSString *, CTCarrier *> *serviceSubscriberCellularProviders API_DEPRECATED("No replacement", ios(12.0, 16.0)) API_AVAILABLE(ios(12.0));
@property (readonly, retain, nullable) CTCarrier *subscriberCellularProvider API_DEPRECATED("No replacement", ios(4.0, 12.0));
@property (nonatomic, copy, nullable) void (^serviceSubscriberCellularProvidersDidUpdateNotifier)(NSString *) API_DEPRECATED("No replacement", ios(12.0, 16.0)) API_AVAILABLE(ios(12.0));
@end
NS_ASSUME_NONNULL_END
