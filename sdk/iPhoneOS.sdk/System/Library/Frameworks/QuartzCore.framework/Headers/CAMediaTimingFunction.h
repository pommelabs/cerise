/* cerise: CAMediaTimingFunction. */
#ifndef CAMEDIATIMINGFUNCTION_H
#define CAMEDIATIMINGFUNCTION_H
#include <QuartzCore/CABase.h>
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CAMediaTimingFunctionName NS_TYPED_ENUM;
@interface CAMediaTimingFunction : NSObject <NSSecureCoding>
+ (instancetype)functionWithName:(CAMediaTimingFunctionName)name;
+ (instancetype)functionWithControlPoints:(float)c1x :(float)c1y :(float)c2x :(float)c2y;
- (instancetype)initWithControlPoints:(float)c1x :(float)c1y :(float)c2x :(float)c2y;
- (void)getControlPointAtIndex:(size_t)idx values:(float[_Nonnull 2])ptr;
@end
CA_EXTERN CAMediaTimingFunctionName const kCAMediaTimingFunctionLinear NS_SWIFT_NAME(CAMediaTimingFunctionName.linear);
CA_EXTERN CAMediaTimingFunctionName const kCAMediaTimingFunctionEaseIn NS_SWIFT_NAME(CAMediaTimingFunctionName.easeIn);
CA_EXTERN CAMediaTimingFunctionName const kCAMediaTimingFunctionEaseOut NS_SWIFT_NAME(CAMediaTimingFunctionName.easeOut);
CA_EXTERN CAMediaTimingFunctionName const kCAMediaTimingFunctionEaseInEaseOut NS_SWIFT_NAME(CAMediaTimingFunctionName.easeInEaseOut);
CA_EXTERN CAMediaTimingFunctionName const kCAMediaTimingFunctionDefault NS_SWIFT_NAME(CAMediaTimingFunctionName.default);
NS_ASSUME_NONNULL_END
#endif
