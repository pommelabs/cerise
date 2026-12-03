/* cerise: UIListContentConfiguration, the standard content of list cells,
   headers and footers (a title, secondary text and an image). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIGeometry.h>
#import <UIKit/UIView.h>
#import <UIKit/NSParagraphStyle.h>
#import <UIKit/UIConfigurationState.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIFont, UIImage, UIImageSymbolConfiguration;

typedef NS_ENUM(NSInteger, UIListContentTextAlignment) {
    UIListContentTextAlignmentNatural = 0,
    UIListContentTextAlignmentCenter = 1,
    UIListContentTextAlignmentJustified = 2,
} API_AVAILABLE(ios(14.0));

typedef NS_ENUM(NSInteger, UIListContentTextTransform) {
    UIListContentTextTransformNone = 0,
    UIListContentTextTransformUppercase = 1,
    UIListContentTextTransformLowercase = 2,
    UIListContentTextTransformCapitalized = 3,
} API_AVAILABLE(ios(14.0));

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UIListContentTextProperties : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, strong) UIFont *font;
@property (nonatomic, strong) UIColor *color;
@property (nonatomic, copy, nullable) UIConfigurationColorTransformer colorTransformer;
- (UIColor *)resolvedColor;
@property (nonatomic) UIListContentTextAlignment alignment;
@property (nonatomic) NSLineBreakMode lineBreakMode;
@property (nonatomic) NSInteger numberOfLines;
@property (nonatomic) BOOL adjustsFontSizeToFitWidth;
@property (nonatomic) CGFloat minimumScaleFactor;
@property (nonatomic) BOOL allowsDefaultTighteningForTruncation;
@property (nonatomic) BOOL adjustsFontForContentSizeCategory;
@property (nonatomic) BOOL showsExpansionTextWhenTruncated;
@property (nonatomic) UIListContentTextTransform transform;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN const CGFloat UIListContentImageStandardDimension API_AVAILABLE(ios(14.0));

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UIListContentImageProperties : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, copy, nullable) UIImageSymbolConfiguration *preferredSymbolConfiguration;
@property (nonatomic, strong, nullable) UIColor *tintColor;
@property (nonatomic, copy, nullable) UIConfigurationColorTransformer tintColorTransformer;
- (UIColor *)resolvedTintColorForTintColor:(UIColor *)tintColor;
@property (nonatomic) CGFloat cornerRadius;
@property (nonatomic) CGSize maximumSize;
@property (nonatomic) CGSize reservedLayoutSize;
@property (nonatomic) BOOL accessibilityIgnoresInvertColors;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UIListContentConfiguration : NSObject <UIContentConfiguration, NSSecureCoding>
+ (instancetype)cellConfiguration;
+ (instancetype)subtitleCellConfiguration;
+ (instancetype)valueCellConfiguration;
+ (instancetype)sidebarCellConfiguration;
+ (instancetype)sidebarSubtitleCellConfiguration;
+ (instancetype)accompaniedSidebarCellConfiguration;
+ (instancetype)accompaniedSidebarSubtitleCellConfiguration;
+ (instancetype)headerConfiguration API_AVAILABLE(ios(18.0));
+ (instancetype)footerConfiguration API_AVAILABLE(ios(18.0));
+ (instancetype)prominentInsetGroupedHeaderConfiguration API_AVAILABLE(ios(15.0));
+ (instancetype)extraProminentInsetGroupedHeaderConfiguration API_AVAILABLE(ios(15.0));
+ (instancetype)plainHeaderConfiguration API_DEPRECATED_WITH_REPLACEMENT("headerConfiguration", ios(14.0, 18.0));
+ (instancetype)plainFooterConfiguration API_DEPRECATED_WITH_REPLACEMENT("footerConfiguration", ios(14.0, 18.0));
+ (instancetype)groupedHeaderConfiguration API_DEPRECATED_WITH_REPLACEMENT("headerConfiguration", ios(14.0, 18.0));
+ (instancetype)groupedFooterConfiguration API_DEPRECATED_WITH_REPLACEMENT("footerConfiguration", ios(14.0, 18.0));
+ (instancetype)sidebarHeaderConfiguration API_DEPRECATED_WITH_REPLACEMENT("headerConfiguration", ios(14.0, 18.0));
@property (nonatomic, strong, nullable) UIImage *image;
@property (nonatomic, readonly) UIListContentImageProperties *imageProperties;
@property (nonatomic, copy, nullable) NSString *text;
@property (nonatomic, copy, nullable) NSAttributedString *attributedText;
@property (nonatomic, readonly) UIListContentTextProperties *textProperties;
@property (nonatomic, copy, nullable) NSString *secondaryText;
@property (nonatomic, copy, nullable) NSAttributedString *secondaryAttributedText;
@property (nonatomic, readonly) UIListContentTextProperties *secondaryTextProperties;
@property (nonatomic) UIAxis axesPreservingSuperviewLayoutMargins;
@property (nonatomic) NSDirectionalEdgeInsets directionalLayoutMargins;
@property (nonatomic) BOOL prefersSideBySideTextAndSecondaryText;
@property (nonatomic) CGFloat imageToTextPadding;
@property (nonatomic) CGFloat textToSecondaryTextHorizontalPadding;
@property (nonatomic) CGFloat textToSecondaryTextVerticalPadding;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UIListContentView : UIView <UIContentView>
- (instancetype)initWithConfiguration:(UIListContentConfiguration *)configuration NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_UNAVAILABLE;
@property (nonatomic, copy) UIListContentConfiguration *configuration;
@property (nonatomic, readonly, nullable) UILayoutGuide *textLayoutGuide;
@property (nonatomic, readonly, nullable) UILayoutGuide *secondaryTextLayoutGuide;
@property (nonatomic, readonly, nullable) UILayoutGuide *imageLayoutGuide;
@end
NS_ASSUME_NONNULL_END
