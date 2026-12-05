/* cerise: UIPasteControl, the system paste button that pastes without the
   pasteboard permission prompt. Written from Apple's public UIKit
   documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIControl.h>
#import <UIKit/UIButtonConfiguration.h>
#import <UIKit/UIPasteConfigurationSupporting.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor;
typedef NS_ENUM(NSUInteger, UIPasteControlDisplayMode) {
    UIPasteControlDisplayModeIconAndLabel = 0,
    UIPasteControlDisplayModeIconOnly = 1,
    UIPasteControlDisplayModeLabelOnly = 2,
    UIPasteControlDisplayModeArrowAndLabel API_AVAILABLE(ios(16.0)) = 3,
} NS_SWIFT_NAME(UIPasteControl.DisplayMode) API_AVAILABLE(ios(16.0));
UIKIT_EXTERN API_AVAILABLE(ios(16.0)) NS_SWIFT_UI_ACTOR NS_SWIFT_NAME(UIPasteControl.Configuration)
@interface UIPasteControlConfiguration : NSObject <NSSecureCoding>
@property (nonatomic) UIPasteControlDisplayMode displayMode;
@property (nonatomic) UIButtonConfigurationCornerStyle cornerStyle;
@property (nonatomic) CGFloat cornerRadius;
@property (nullable, nonatomic, strong) UIColor *baseForegroundColor;
@property (nullable, nonatomic, strong) UIColor *baseBackgroundColor;
@end
UIKIT_EXTERN API_AVAILABLE(ios(16.0)) NS_SWIFT_UI_ACTOR
@interface UIPasteControl : UIControl
@property (nonatomic, readonly) UIPasteControlConfiguration *configuration;
@property (nonatomic, weak, nullable) id<UIPasteConfigurationSupporting> target;
- (instancetype)initWithConfiguration:(UIPasteControlConfiguration *)configuration NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithFrame:(CGRect)frame NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@end
NS_ASSUME_NONNULL_END
