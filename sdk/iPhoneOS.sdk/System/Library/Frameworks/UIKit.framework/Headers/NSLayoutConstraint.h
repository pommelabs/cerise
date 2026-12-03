/* cerise: NSLayoutConstraint. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class NSLayoutXAxisAnchor, NSLayoutYAxisAnchor, NSLayoutDimension, NSLayoutAnchor, UIView;
typedef float UILayoutPriority NS_TYPED_EXTENSIBLE_ENUM;
static const UILayoutPriority UILayoutPriorityRequired NS_SWIFT_NAME(required) = 1000.0;
static const UILayoutPriority UILayoutPriorityDefaultHigh NS_SWIFT_NAME(defaultHigh) = 750.0;
static const UILayoutPriority UILayoutPriorityDefaultLow NS_SWIFT_NAME(defaultLow) = 250.0;
static const UILayoutPriority UILayoutPriorityFittingSizeLevel NS_SWIFT_NAME(fittingSizeLevel) = 50.0;
typedef NS_ENUM(NSInteger, NSLayoutRelation) {
    NSLayoutRelationLessThanOrEqual = -1,
    NSLayoutRelationEqual = 0,
    NSLayoutRelationGreaterThanOrEqual = 1,
};
typedef NS_ENUM(NSInteger, NSLayoutAttribute) {
    NSLayoutAttributeNotAnAttribute = 0,
    NSLayoutAttributeLeft = 1,
    NSLayoutAttributeRight = 2,
    NSLayoutAttributeTop = 3,
    NSLayoutAttributeBottom = 4,
    NSLayoutAttributeLeading = 5,
    NSLayoutAttributeTrailing = 6,
    NSLayoutAttributeWidth = 7,
    NSLayoutAttributeHeight = 8,
    NSLayoutAttributeCenterX = 9,
    NSLayoutAttributeCenterY = 10,
    NSLayoutAttributeLastBaseline = 11,
    NSLayoutAttributeFirstBaseline = 12,
};
typedef NS_OPTIONS(NSUInteger, NSLayoutFormatOptions) {
    NSLayoutFormatAlignAllLeft = 2,
    NSLayoutFormatAlignAllRight = 4,
    NSLayoutFormatAlignAllTop = 8,
    NSLayoutFormatAlignAllBottom = 16,
    NSLayoutFormatAlignAllLeading = 32,
    NSLayoutFormatAlignAllTrailing = 64,
    NSLayoutFormatAlignAllCenterX = 0x200,
    NSLayoutFormatAlignAllCenterY = 0x400,
    NSLayoutFormatAlignAllLastBaseline = 0x800,
    NSLayoutFormatAlignAllFirstBaseline = 0x1000,
    NSLayoutFormatAlignAllBaseline = 0x800,
    NSLayoutFormatAlignmentMask = 65535,
    NSLayoutFormatDirectionLeadingToTrailing = 0,
    NSLayoutFormatDirectionLeftToRight = 0x10000,
    NSLayoutFormatDirectionRightToLeft = 0x20000,
    NSLayoutFormatDirectionMask = 0x30000,
    NSLayoutFormatSpacingEdgeToEdge = 0,
    NSLayoutFormatSpacingBaselineToBaseline = 0x80000,
    NSLayoutFormatSpacingMask = 0x80000,
};
UIKIT_EXTERN NSDictionary<NSString *, id> *_NSDictionaryOfVariableBindings(NSString *commaSeparatedKeysString, _Nullable id firstValue, ...);
#define NSDictionaryOfVariableBindings(...) _NSDictionaryOfVariableBindings(@"" # __VA_ARGS__, __VA_ARGS__, nil)
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface NSLayoutConstraint : NSObject
+ (NSArray<NSLayoutConstraint *> *)constraintsWithVisualFormat:(NSString *)format options:(NSLayoutFormatOptions)opts metrics:(nullable NSDictionary<NSString *, id> *)metrics views:(NSDictionary<NSString *, id> *)views;
+ (instancetype)constraintWithItem:(id)view1 attribute:(NSLayoutAttribute)attr1 relatedBy:(NSLayoutRelation)relation toItem:(nullable id)view2 attribute:(NSLayoutAttribute)attr2 multiplier:(CGFloat)multiplier constant:(CGFloat)c;
@property UILayoutPriority priority;
@property BOOL shouldBeArchived;
@property (nullable, readonly, weak) id firstItem;
@property (nullable, readonly, weak) id secondItem;
@property (readonly) NSLayoutAttribute firstAttribute;
@property (readonly) NSLayoutAttribute secondAttribute;
@property (readonly, copy) NSLayoutAnchor *firstAnchor;
@property (readonly, copy, nullable) NSLayoutAnchor *secondAnchor;
@property (readonly) NSLayoutRelation relation;
@property (readonly) CGFloat multiplier;
@property CGFloat constant;
@property (getter=isActive) BOOL active;
+ (void)activateConstraints:(NSArray<NSLayoutConstraint *> *)constraints;
+ (void)deactivateConstraints:(NSArray<NSLayoutConstraint *> *)constraints;
@property (nullable, copy) NSString *identifier;
@end
NS_ASSUME_NONNULL_END
