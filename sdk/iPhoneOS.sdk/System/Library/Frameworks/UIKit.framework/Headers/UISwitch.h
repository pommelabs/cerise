/* cerise: UISwitch. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIControl.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIImage;
typedef NS_ENUM(NSInteger, UISwitchStyle) {
    UISwitchStyleAutomatic = 0,
    UISwitchStyleCheckbox = 1,
    UISwitchStyleSliding = 2,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UISwitch : UIControl <NSCoding>
@property (nullable, nonatomic, strong) UIColor *onTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIColor *thumbTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(6.0));
@property (nullable, nonatomic, strong) UIImage *onImage UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(6.0));
@property (nullable, nonatomic, strong) UIImage *offImage UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(6.0));
@property (nullable, nonatomic, copy) NSString *title API_AVAILABLE(ios(14.0));
@property (nonatomic, readonly) UISwitchStyle style API_AVAILABLE(ios(14.0));
@property (nonatomic) UISwitchStyle preferredStyle API_AVAILABLE(ios(14.0));
@property (nonatomic, getter=isOn) BOOL on;
- (instancetype)initWithFrame:(CGRect)frame NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (void)setOn:(BOOL)on animated:(BOOL)animated;
@end
NS_ASSUME_NONNULL_END
