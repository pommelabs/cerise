/* cerise: UIKeyCommand. */
#import <Foundation/Foundation.h>
#import <UIKit/UICommand.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIKeyCommand : UICommand
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nonatomic, copy) NSString *title;
@property (nullable, nonatomic, copy) UIImage *image;
@property (nullable, nonatomic, copy) NSString *discoverabilityTitle;
@property (nullable, nonatomic, readonly) SEL action;
@property (nullable, nonatomic, readonly) NSString *input;
@property (nonatomic, readonly) UIKeyModifierFlags modifierFlags;
@property (nullable, nonatomic, readonly) id propertyList;
@property (nonatomic) UIMenuElementAttributes attributes;
@property (nonatomic) UIMenuElementState state;
@property (nonatomic, readonly) NSArray<UICommandAlternate *> *alternates;
@property (nonatomic) BOOL wantsPriorityOverSystemBehavior;
@property (nonatomic) BOOL allowsAutomaticLocalization;
@property (nonatomic) BOOL allowsAutomaticMirroring;
+ (instancetype)commandWithTitle:(NSString *)title image:(nullable UIImage *)image action:(SEL)action input:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags propertyList:(nullable id)propertyList NS_REFINED_FOR_SWIFT;
+ (instancetype)commandWithTitle:(NSString *)title image:(nullable UIImage *)image action:(SEL)action input:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags propertyList:(nullable id)propertyList alternates:(NSArray<UICommandAlternate *> *)alternates NS_REFINED_FOR_SWIFT;
+ (instancetype)keyCommandWithInput:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags action:(SEL)action;
+ (instancetype)keyCommandWithInput:(NSString *)input modifierFlags:(UIKeyModifierFlags)modifierFlags action:(SEL)action discoverabilityTitle:(NSString *)discoverabilityTitle API_DEPRECATED("", ios(9.0, 13.0));
@end
NS_ASSUME_NONNULL_END
