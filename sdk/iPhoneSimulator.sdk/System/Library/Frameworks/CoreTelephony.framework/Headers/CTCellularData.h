/* cerise: CTCellularData, whether the app may use cellular data. Written
   from Apple's public CoreTelephony documentation. */
#import <Foundation/Foundation.h>
#import <CoreTelephony/CoreTelephonyDefines.h>
NS_ASSUME_NONNULL_BEGIN

typedef NS_ENUM(NSUInteger, CTCellularDataRestrictedState) {
    kCTCellularDataRestrictedStateUnknown,
    kCTCellularDataRestricted,
    kCTCellularDataNotRestricted
};

typedef void (^CellularDataRestrictionDidUpdateNotifier)(CTCellularDataRestrictedState);

CORETELEPHONY_CLASS_AVAILABLE(9.0)
API_AVAILABLE(ios(9.0))
@interface CTCellularData : NSObject
@property (copy, nullable) CellularDataRestrictionDidUpdateNotifier cellularDataRestrictionDidUpdateNotifier;
@property (nonatomic, readonly) CTCellularDataRestrictedState restrictedState;
@end

NS_ASSUME_NONNULL_END
