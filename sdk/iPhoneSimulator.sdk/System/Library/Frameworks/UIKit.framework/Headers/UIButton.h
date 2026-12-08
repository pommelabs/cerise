/* cerise: UIButton. */
#import <Foundation/Foundation.h>
#import <UIKit/UIControl.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIImage.h>
#import <UIKit/UIFont.h>
#import <UIKit/UILabel.h>
#import <UIKit/UIImageView.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIMenu;
typedef NS_ENUM(NSInteger, UIButtonType) {
    UIButtonTypeCustom = 0,
    UIButtonTypeRoundedRect = 1,
    UIButtonTypeSystem = 1,
    UIButtonTypeDetailDisclosure = 2,
    UIButtonTypeInfoLight = 3,
    UIButtonTypeInfoDark = 4,
    UIButtonTypeContactAdd = 5,
    UIButtonTypeClose = 7,
};
typedef NS_ENUM(NSInteger, UIButtonRole) {
    UIButtonRoleNormal = 0,
    UIButtonRolePrimary = 1,
    UIButtonRoleCancel = 2,
    UIButtonRoleDestructive = 3,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIButton : UIControl
- (instancetype)initWithFrame:(CGRect)frame NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithFrame:(CGRect)frame primaryAction:(nullable UIAction *)primaryAction API_AVAILABLE(ios(14.0));
+ (instancetype)buttonWithType:(UIButtonType)buttonType;
+ (instancetype)systemButtonWithImage:(UIImage *)image target:(nullable id)target action:(nullable SEL)action API_AVAILABLE(ios(13.0));
+ (instancetype)systemButtonWithPrimaryAction:(nullable UIAction *)primaryAction API_AVAILABLE(ios(14.0));
+ (instancetype)buttonWithType:(UIButtonType)buttonType primaryAction:(nullable UIAction *)primaryAction API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly) UIButtonType buttonType;
@property (nonatomic) UIButtonRole role API_AVAILABLE(ios(14.0));
@property (nonatomic, strong, nullable) UIMenu *menu API_AVAILABLE(ios(14.0));
@property (nonatomic) UIContextMenuConfigurationElementOrder preferredMenuElementOrder API_AVAILABLE(ios(16.0));
@property (nonatomic) BOOL changesSelectionAsPrimaryAction API_AVAILABLE(ios(15.0));
@property (null_resettable, nonatomic, strong) UIColor *tintColor API_AVAILABLE(ios(5.0));
- (void)setTitle:(nullable NSString *)title forState:(UIControlState)state;
- (void)setTitleColor:(nullable UIColor *)color forState:(UIControlState)state;
- (void)setTitleShadowColor:(nullable UIColor *)color forState:(UIControlState)state;
- (void)setImage:(nullable UIImage *)image forState:(UIControlState)state;
- (void)setBackgroundImage:(nullable UIImage *)image forState:(UIControlState)state;
- (void)setPreferredSymbolConfiguration:(nullable UIImageSymbolConfiguration *)configuration forImageInState:(UIControlState)state API_AVAILABLE(ios(13.0));
- (void)setAttributedTitle:(nullable NSAttributedString *)title forState:(UIControlState)state API_AVAILABLE(ios(6.0));
- (nullable NSString *)titleForState:(UIControlState)state;
- (nullable UIColor *)titleColorForState:(UIControlState)state;
- (nullable UIColor *)titleShadowColorForState:(UIControlState)state;
- (nullable UIImage *)imageForState:(UIControlState)state;
- (nullable UIImage *)backgroundImageForState:(UIControlState)state;
- (nullable NSAttributedString *)attributedTitleForState:(UIControlState)state API_AVAILABLE(ios(6.0));
@property (nullable, nonatomic, readonly, strong) NSString *currentTitle;
@property (nonatomic, readonly, strong) UIColor *currentTitleColor;
@property (nullable, nonatomic, readonly, strong) UIColor *currentTitleShadowColor;
@property (nullable, nonatomic, readonly, strong) UIImage *currentImage;
@property (nullable, nonatomic, readonly, strong) UIImage *currentBackgroundImage;
@property (nullable, nonatomic, readonly, strong) NSAttributedString *currentAttributedTitle API_AVAILABLE(ios(6.0));
@property (nullable, nonatomic, readonly, strong) UILabel *titleLabel;
@property (nullable, nonatomic, readonly, strong) UIImageView *imageView;
@property (nullable, nonatomic, readonly, strong) UILabel *subtitleLabel API_AVAILABLE(ios(15.0));
@property (nonatomic) UIEdgeInsets contentEdgeInsets API_DEPRECATED("", ios(2.0, 15.0));
@property (nonatomic) UIEdgeInsets titleEdgeInsets API_DEPRECATED("", ios(2.0, 15.0));
@property (nonatomic) UIEdgeInsets imageEdgeInsets API_DEPRECATED("", ios(2.0, 15.0));
@property (nonatomic) BOOL adjustsImageWhenHighlighted API_DEPRECATED("", ios(2.0, 15.0));
@property (nonatomic) BOOL adjustsImageWhenDisabled API_DEPRECATED("", ios(2.0, 15.0));
@property (nonatomic) BOOL showsTouchWhenHighlighted API_DEPRECATED("", ios(2.0, 15.0));
@end
NS_ASSUME_NONNULL_END
