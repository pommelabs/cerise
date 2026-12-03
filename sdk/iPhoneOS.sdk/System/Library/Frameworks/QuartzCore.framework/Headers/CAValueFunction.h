/* cerise: CAValueFunction. */
#import <QuartzCore/CABase.h>
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CAValueFunctionName NS_TYPED_ENUM;
@interface CAValueFunction : NSObject <NSSecureCoding>
+ (nullable instancetype)functionWithName:(CAValueFunctionName)name;
@property (readonly) CAValueFunctionName name;
@end
CA_EXTERN CAValueFunctionName const kCAValueFunctionRotateX NS_SWIFT_NAME(CAValueFunctionName.rotateX);
CA_EXTERN CAValueFunctionName const kCAValueFunctionRotateY NS_SWIFT_NAME(CAValueFunctionName.rotateY);
CA_EXTERN CAValueFunctionName const kCAValueFunctionRotateZ NS_SWIFT_NAME(CAValueFunctionName.rotateZ);
CA_EXTERN CAValueFunctionName const kCAValueFunctionScale NS_SWIFT_NAME(CAValueFunctionName.scale);
CA_EXTERN CAValueFunctionName const kCAValueFunctionTranslate NS_SWIFT_NAME(CAValueFunctionName.translate);
NS_ASSUME_NONNULL_END
