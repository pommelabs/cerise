/* cerise: UIButtonConfiguration, which describes a button's look and
   content (titles, image, insets, colours) in one value. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIFont.h>
#import <UIKit/UIConfigurationState.h>
#import <UIKit/UIBackgroundConfiguration.h>
#import <UIKit/UIButton.h>
#import <UIKit/UISymbolContentTransition.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIImage, UIImageSymbolConfiguration;

typedef NS_ENUM(NSInteger, UIButtonConfigurationSize) {
    UIButtonConfigurationSizeMedium = 0,
    UIButtonConfigurationSizeSmall = 1,
    UIButtonConfigurationSizeMini = 2,
    UIButtonConfigurationSizeLarge = 3,
} API_AVAILABLE(ios(15.0));

typedef NS_ENUM(NSInteger, UIButtonConfigurationTitleAlignment) {
    UIButtonConfigurationTitleAlignmentAutomatic = 0,
    UIButtonConfigurationTitleAlignmentLeading = 1,
    UIButtonConfigurationTitleAlignmentCenter = 2,
    UIButtonConfigurationTitleAlignmentTrailing = 3,
} API_AVAILABLE(ios(15.0));

typedef NS_ENUM(NSInteger, UIButtonConfigurationCornerStyle) {
    UIButtonConfigurationCornerStyleFixed = -1,
    UIButtonConfigurationCornerStyleDynamic = 0,
    UIButtonConfigurationCornerStyleSmall = 1,
    UIButtonConfigurationCornerStyleMedium = 2,
    UIButtonConfigurationCornerStyleLarge = 3,
    UIButtonConfigurationCornerStyleCapsule = 4,
} API_AVAILABLE(ios(15.0));

typedef NS_ENUM(NSInteger, UIButtonConfigurationMacIdiomStyle) {
    UIButtonConfigurationMacIdiomStyleAutomatic = 0,
    UIButtonConfigurationMacIdiomStyleBordered = 1,
    UIButtonConfigurationMacIdiomStyleBorderless = 2,
    UIButtonConfigurationMacIdiomStyleBorderlessTinted = 3,
} API_AVAILABLE(ios(15.0));

typedef NS_ENUM(NSInteger, UIButtonConfigurationIndicator) {
    UIButtonConfigurationIndicatorAutomatic = 0,
    UIButtonConfigurationIndicatorNone = 1,
    UIButtonConfigurationIndicatorPopup = 2,
} API_AVAILABLE(ios(15.0));


UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(15.0))
@interface UIButtonConfiguration : NSObject <NSCopying, NSSecureCoding>
+ (instancetype)plainButtonConfiguration;
+ (instancetype)tintedButtonConfiguration;
+ (instancetype)grayButtonConfiguration;
+ (instancetype)filledButtonConfiguration;
+ (instancetype)borderlessButtonConfiguration;
+ (instancetype)borderedButtonConfiguration;
+ (instancetype)borderedTintedButtonConfiguration;
+ (instancetype)borderedProminentButtonConfiguration;
+ (instancetype)glassButtonConfiguration API_AVAILABLE(ios(26.0));
+ (instancetype)clearGlassButtonConfiguration API_AVAILABLE(ios(26.0));
+ (instancetype)prominentGlassButtonConfiguration API_AVAILABLE(ios(26.0));
+ (instancetype)prominentClearGlassButtonConfiguration API_AVAILABLE(ios(26.0));
- (instancetype)updatedConfigurationForButton:(UIButton *)button NS_SWIFT_NAME(updated(for:));
@property (nonatomic, copy) UIBackgroundConfiguration *background;
@property (nonatomic) UIButtonConfigurationCornerStyle cornerStyle;
@property (nonatomic) UIButtonConfigurationSize buttonSize;
@property (nonatomic) UIButtonConfigurationMacIdiomStyle macIdiomStyle;
@property (nonatomic, strong, nullable) UIColor *baseForegroundColor;
@property (nonatomic, strong, nullable) UIColor *baseBackgroundColor;
@property (nonatomic, strong, nullable) UIImage *image;
@property (nonatomic, copy, nullable) UISymbolContentTransition *symbolContentTransition API_AVAILABLE(ios(26.0));
@property (nonatomic, copy, nullable) UIConfigurationColorTransformer imageColorTransformer;
@property (nonatomic, copy, nullable) UIImageSymbolConfiguration *preferredSymbolConfigurationForImage;
@property (nonatomic) BOOL showsActivityIndicator;
@property (nonatomic, copy, nullable) UIConfigurationColorTransformer activityIndicatorColorTransformer;
@property (nonatomic, copy, nullable) NSString *title;
@property (nonatomic, copy, nullable) NSAttributedString *attributedTitle;
@property (nonatomic, copy, nullable) UIConfigurationTextAttributesTransformer titleTextAttributesTransformer;
@property (nonatomic) NSLineBreakMode titleLineBreakMode API_AVAILABLE(ios(15.0));
@property (nonatomic, copy, nullable) NSString *subtitle;
@property (nonatomic, copy, nullable) NSAttributedString *attributedSubtitle;
@property (nonatomic, copy, nullable) UIConfigurationTextAttributesTransformer subtitleTextAttributesTransformer;
@property (nonatomic) NSLineBreakMode subtitleLineBreakMode API_AVAILABLE(ios(15.0));
@property (nonatomic) UIButtonConfigurationIndicator indicator API_AVAILABLE(ios(16.0));
@property (nonatomic, copy, nullable) UIConfigurationColorTransformer indicatorColorTransformer API_AVAILABLE(ios(16.0));
@property (nonatomic) NSDirectionalEdgeInsets contentInsets;
- (void)setDefaultContentInsets;
@property (nonatomic) NSDirectionalRectEdge imagePlacement;
@property (nonatomic) CGFloat imagePadding;
@property (nonatomic) CGFloat titlePadding;
@property (nonatomic) UIButtonConfigurationTitleAlignment titleAlignment;
@property (nonatomic) BOOL automaticallyUpdateForSelection;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

typedef void (^UIButtonConfigurationUpdateHandler)(__kindof UIButton *button) API_AVAILABLE(ios(15.0));

@interface UIButton (UIButtonConfiguration)
+ (instancetype)buttonWithConfiguration:(UIButtonConfiguration *)configuration primaryAction:(nullable UIAction *)primaryAction API_AVAILABLE(ios(15.0));
@property (nonatomic, copy, nullable) UIButtonConfiguration *configuration API_AVAILABLE(ios(15.0));
- (void)setNeedsUpdateConfiguration API_AVAILABLE(ios(15.0));
- (void)updateConfiguration API_AVAILABLE(ios(15.0));
@property (nonatomic, copy, nullable) UIButtonConfigurationUpdateHandler configurationUpdateHandler API_AVAILABLE(ios(15.0));
@property (nonatomic) BOOL automaticallyUpdatesConfiguration API_AVAILABLE(ios(15.0));
@property (nonatomic, getter=isHeld) BOOL held API_AVAILABLE(ios(16.0));
@end
NS_ASSUME_NONNULL_END
