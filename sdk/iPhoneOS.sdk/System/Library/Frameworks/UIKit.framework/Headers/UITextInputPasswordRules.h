/* cerise: UITextInputPasswordRules. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_SENDABLE
API_AVAILABLE(ios(12.0))
@interface UITextInputPasswordRules : NSObject <NSSecureCoding, NSCopying>
@property (nonatomic, readonly) NSString *passwordRulesDescriptor;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
+ (instancetype)passwordRulesWithDescriptor:(NSString *)passwordRulesDescriptor;
@end
NS_ASSUME_NONNULL_END
