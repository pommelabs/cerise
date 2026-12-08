/* cerise: UIFontDescriptor. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(unsigned int, UIFontDescriptorSymbolicTraits) {
    UIFontDescriptorTraitItalic = 1,
    UIFontDescriptorTraitBold = 2,
    UIFontDescriptorTraitExpanded = 32,
    UIFontDescriptorTraitCondensed = 64,
    UIFontDescriptorTraitMonoSpace = 0x400,
    UIFontDescriptorTraitVertical = 0x800,
    UIFontDescriptorTraitUIOptimized = 0x1000,
    UIFontDescriptorTraitTightLeading = 0x8000,
    UIFontDescriptorTraitLooseLeading = 0x10000,
    UIFontDescriptorClassMask = 0xf0000000,
    UIFontDescriptorClassUnknown = 0,
    UIFontDescriptorClassOldStyleSerifs = 0x10000000,
    UIFontDescriptorClassTransitionalSerifs = 0x20000000,
    UIFontDescriptorClassModernSerifs = 0x30000000,
    UIFontDescriptorClassClarendonSerifs = 0x40000000,
    UIFontDescriptorClassSlabSerifs = 0x50000000,
    UIFontDescriptorClassFreeformSerifs = 0x70000000,
    UIFontDescriptorClassSansSerif = 0x80000000,
    UIFontDescriptorClassOrnamentals = 0x90000000,
    UIFontDescriptorClassScripts = 0xa0000000,
    UIFontDescriptorClassSymbolic = 0xc0000000,
};
typedef unsigned long UIFontDescriptorClass;
typedef NSString *UIFontTextStyle NS_TYPED_ENUM NS_SWIFT_NAME(UIFont.TextStyle);
typedef NSString *UIFontDescriptorAttributeName NS_TYPED_ENUM NS_SWIFT_NAME(UIFontDescriptor.AttributeName);
typedef NSString *UIFontDescriptorTraitKey NS_TYPED_ENUM NS_SWIFT_NAME(UIFontDescriptor.TraitKey);
typedef NSString *UIFontDescriptorFeatureKey NS_TYPED_EXTENSIBLE_ENUM NS_SWIFT_NAME(UIFontDescriptor.FeatureKey);
typedef CGFloat UIFontWeight NS_TYPED_EXTENSIBLE_ENUM NS_SWIFT_NAME(UIFont.Weight);
typedef CGFloat UIFontWidth NS_TYPED_EXTENSIBLE_ENUM NS_SWIFT_NAME(UIFont.Width);
typedef NSString *UIFontDescriptorSystemDesign NS_TYPED_ENUM NS_SWIFT_NAME(UIFontDescriptor.SystemDesign);
@class NSMutableDictionary, NSDictionary, NSArray, NSSet, UITraitCollection;
UIKIT_EXTERN NS_SWIFT_SENDABLE
API_AVAILABLE(ios(7.0))
@interface UIFontDescriptor : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly) NSString *postscriptName;
@property (nonatomic, readonly) CGFloat pointSize;
@property (nonatomic, readonly) CGAffineTransform matrix;
@property (nonatomic, readonly) UIFontDescriptorSymbolicTraits symbolicTraits;
- (nullable id)objectForKey:(UIFontDescriptorAttributeName)anAttribute;
@property (nonatomic, readonly) NSDictionary<UIFontDescriptorAttributeName, id> *fontAttributes;
- (NSArray<UIFontDescriptor *> *)matchingFontDescriptorsWithMandatoryKeys:(nullable NSSet<UIFontDescriptorAttributeName> *)mandatoryKeys;
+ (UIFontDescriptor *)fontDescriptorWithFontAttributes:(NSDictionary<UIFontDescriptorAttributeName, id> *)attributes;
+ (UIFontDescriptor *)fontDescriptorWithName:(NSString *)fontName size:(CGFloat)size;
+ (UIFontDescriptor *)fontDescriptorWithName:(NSString *)fontName matrix:(CGAffineTransform)matrix;
+ (UIFontDescriptor *)preferredFontDescriptorWithTextStyle:(UIFontTextStyle)style;
+ (UIFontDescriptor *)preferredFontDescriptorWithTextStyle:(UIFontTextStyle)style compatibleWithTraitCollection:(nullable UITraitCollection *)traitCollection API_AVAILABLE(ios(10.0));
- (instancetype)initWithFontAttributes:(NSDictionary<UIFontDescriptorAttributeName, id> *)attributes NS_DESIGNATED_INITIALIZER;
- (UIFontDescriptor *)fontDescriptorByAddingAttributes:(NSDictionary<UIFontDescriptorAttributeName, id> *)attributes;
- (UIFontDescriptor *)fontDescriptorWithSize:(CGFloat)newPointSize;
- (UIFontDescriptor *)fontDescriptorWithMatrix:(CGAffineTransform)matrix;
- (UIFontDescriptor *)fontDescriptorWithFace:(NSString *)newFace;
- (UIFontDescriptor *)fontDescriptorWithFamily:(NSString *)newFamily;
- (nullable UIFontDescriptor *)fontDescriptorWithSymbolicTraits:(UIFontDescriptorSymbolicTraits)symbolicTraits;
- (nullable UIFontDescriptor *)fontDescriptorWithDesign:(UIFontDescriptorSystemDesign)design API_AVAILABLE(ios(13.0));
@end
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorFamilyAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorNameAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorFaceAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorSizeAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorVisibleNameAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorMatrixAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorCharacterSetAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorCascadeListAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorTraitsAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorFixedAdvanceAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorFeatureSettingsAttribute;
UIKIT_EXTERN UIFontDescriptorAttributeName const UIFontDescriptorTextStyleAttribute;
UIKIT_EXTERN UIFontDescriptorTraitKey const UIFontSymbolicTrait;
UIKIT_EXTERN UIFontDescriptorTraitKey const UIFontWeightTrait;
UIKIT_EXTERN UIFontDescriptorTraitKey const UIFontWidthTrait;
UIKIT_EXTERN UIFontDescriptorTraitKey const UIFontSlantTrait;
UIKIT_EXTERN const UIFontWeight UIFontWeightUltraLight;
UIKIT_EXTERN const UIFontWeight UIFontWeightThin;
UIKIT_EXTERN const UIFontWeight UIFontWeightLight;
UIKIT_EXTERN const UIFontWeight UIFontWeightRegular;
UIKIT_EXTERN const UIFontWeight UIFontWeightMedium;
UIKIT_EXTERN const UIFontWeight UIFontWeightSemibold;
UIKIT_EXTERN const UIFontWeight UIFontWeightBold;
UIKIT_EXTERN const UIFontWeight UIFontWeightHeavy;
UIKIT_EXTERN const UIFontWeight UIFontWeightBlack;
UIKIT_EXTERN const UIFontWidth UIFontWidthCondensed;
UIKIT_EXTERN const UIFontWidth UIFontWidthStandard;
UIKIT_EXTERN const UIFontWidth UIFontWidthExpanded;
UIKIT_EXTERN const UIFontWidth UIFontWidthCompressed;
UIKIT_EXTERN UIFontDescriptorFeatureKey const UIFontFeatureTypeIdentifierKey;
UIKIT_EXTERN UIFontDescriptorFeatureKey const UIFontFeatureSelectorIdentifierKey;
UIKIT_EXTERN UIFontDescriptorSystemDesign const UIFontDescriptorSystemDesignDefault;
UIKIT_EXTERN UIFontDescriptorSystemDesign const UIFontDescriptorSystemDesignRounded;
UIKIT_EXTERN UIFontDescriptorSystemDesign const UIFontDescriptorSystemDesignSerif;
UIKIT_EXTERN UIFontDescriptorSystemDesign const UIFontDescriptorSystemDesignMonospaced;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleLargeTitle;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleTitle1;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleTitle2;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleTitle3;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleHeadline;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleSubheadline;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleBody;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleCallout;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleFootnote;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleCaption1;
UIKIT_EXTERN UIFontTextStyle const UIFontTextStyleCaption2;
NS_ASSUME_NONNULL_END
