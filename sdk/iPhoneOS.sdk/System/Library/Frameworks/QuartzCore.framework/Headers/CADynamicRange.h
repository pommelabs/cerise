/* cerise: CADynamicRange (iOS 17), the dynamic range a layer asks to be
   displayed with (CALayer's preferredDynamicRange). Written from Apple's
   CADynamicRange documentation. */
#import <QuartzCore/CABase.h>
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CADynamicRange NS_TYPED_ENUM API_AVAILABLE(ios(17.0));
CA_EXTERN CADynamicRange const CADynamicRangeAutomatic API_AVAILABLE(ios(26.0));
CA_EXTERN CADynamicRange const CADynamicRangeStandard API_AVAILABLE(ios(26.0));
CA_EXTERN CADynamicRange const CADynamicRangeConstrainedHigh API_AVAILABLE(ios(26.0));
CA_EXTERN CADynamicRange const CADynamicRangeHigh API_AVAILABLE(ios(26.0));
NS_ASSUME_NONNULL_END
