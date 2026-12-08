/* cerise: UIKeyCommand. */
#import <Foundation/Foundation.h>
#import <UIKit/UICommand.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(7.0))
@interface UIKeyCommand : UICommand
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nonatomic, copy) NSString *title API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, copy) UIImage *image API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, copy) NSString *discoverabilityTitle API_AVAILABLE(ios(9.0));
@property (nullable, nonatomic, readonly) SEL action;
@property (nullable, nonatomic, readonly) NSString *input;
@property (nonatomic, readonly) UIKeyModifierFlags modifierFlags;
@property (nullable, nonatomic, readonly) id propertyList API_AVAILABLE(ios(13.0));
@property (nonatomic) UIMenuElementAttributes attributes API_AVAILABLE(ios(13.0));
@property (nonatomic) UIMenuElementState state API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly) NSArray<UICommandAlternate *> *alternates API_AVAILABLE(ios(13.0));
@property (nonatomic) BOOL wantsPriorityOverSystemBehavior API_AVAILABLE(ios(15.0));
@property (nonatomic) BOOL allowsAutomaticLocalization API_AVAILABLE(ios(15.0));
@property (nonatomic) BOOL allowsAutomaticMirroring API_AVAILABLE(ios(15.0));
+ (instancetype)commandWithTitle:(NSString *)title image:(nullable UIImage *)image action:(SEL)action input:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags propertyList:(nullable id)propertyList NS_REFINED_FOR_SWIFT;
+ (instancetype)commandWithTitle:(NSString *)title image:(nullable UIImage *)image action:(SEL)action input:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags propertyList:(nullable id)propertyList alternates:(NSArray<UICommandAlternate *> *)alternates NS_REFINED_FOR_SWIFT;
+ (instancetype)keyCommandWithInput:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags action:(SEL)action;
+ (instancetype)keyCommandWithInput:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags action:(SEL)action discoverabilityTitle:(NSString *)discoverabilityTitle API_DEPRECATED("", ios(9.0, 13.0));
@end
NS_ASSUME_NONNULL_END
