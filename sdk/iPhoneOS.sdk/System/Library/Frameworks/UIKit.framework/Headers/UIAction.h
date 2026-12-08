/* cerise: UIAction. */
#import <Foundation/Foundation.h>
#import <UIKit/UIMenuElement.h>
NS_ASSUME_NONNULL_BEGIN
@class UIAction;
typedef NSString *UIActionIdentifier NS_TYPED_EXTENSIBLE_ENUM;
typedef void (^UIActionHandler)(__kindof UIAction *action);
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UIAction : UIMenuElement
@property (nonatomic, copy) NSString *title;
@property (nullable, nonatomic, copy) UIImage *image;
@property (nullable, nonatomic, copy) NSString *discoverabilityTitle;
@property (nonatomic, readonly) UIActionIdentifier identifier;
@property (nonatomic) UIMenuElementAttributes attributes;
@property (nonatomic) UIMenuElementState state;
@property (nullable, nonatomic, readonly) id sender API_AVAILABLE(ios(14.0));
+ (instancetype)actionWithHandler:(UIActionHandler)handler NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
+ (instancetype)actionWithTitle:(NSString *)title image:(nullable UIImage *)image identifier:(nullable UIActionIdentifier)identifier handler:(UIActionHandler)handler NS_REFINED_FOR_SWIFT;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
