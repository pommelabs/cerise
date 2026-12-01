/* cerise: CAValueFunction. */
#import <QuartzCore/CABase.h>
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CAValueFunctionName NS_TYPED_ENUM;
@interface CAValueFunction : NSObject <NSSecureCoding>
+ (nullable instancetype)functionWithName:(CAValueFunctionName)name;
@property (readonly) CAValueFunctionName name;
@end
CA_EXTERN CAValueFunctionName const kCAValueFunctionRotateX;
CA_EXTERN CAValueFunctionName const kCAValueFunctionRotateY;
CA_EXTERN CAValueFunctionName const kCAValueFunctionRotateZ;
CA_EXTERN CAValueFunctionName const kCAValueFunctionScale;
CA_EXTERN CAValueFunctionName const kCAValueFunctionTranslate;
NS_ASSUME_NONNULL_END
