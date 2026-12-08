/* cerise: UIProgressView, a bar showing how far a task has got. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIView.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIImage;
typedef NS_ENUM(NSInteger, UIProgressViewStyle) {
    UIProgressViewStyleDefault,
    UIProgressViewStyleBar,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIProgressView : UIView <NSCoding>
- (instancetype)initWithFrame:(CGRect)frame NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (instancetype)initWithProgressViewStyle:(UIProgressViewStyle)style;
@property (nonatomic) UIProgressViewStyle progressViewStyle;
@property (nonatomic) float progress;
@property (nonatomic, strong, nullable) UIColor *progressTintColor API_AVAILABLE(ios(5.0));
@property (nonatomic, strong, nullable) UIColor *trackTintColor API_AVAILABLE(ios(5.0));
@property (nonatomic, strong, nullable) UIImage *progressImage API_AVAILABLE(ios(5.0));
@property (nonatomic, strong, nullable) UIImage *trackImage API_AVAILABLE(ios(5.0));
- (void)setProgress:(float)progress animated:(BOOL)animated API_AVAILABLE(ios(5.0));
@property (nonatomic, strong, nullable) NSProgress *observedProgress API_AVAILABLE(ios(9.0));
@end
NS_ASSUME_NONNULL_END
