/* cerise: trait definitions, overrides and change registration. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIInterface.h>
#import <UIKit/UIDevice.h>
#import <UIKit/UIContentSizeCategory.h>
#import <UIKit/UITraitCollection.h>
#import <UIKit/UITabAccessory.h>
#import <UIKit/UIView.h>
#import <UIKit/UIViewController.h>
#import <UIKit/UIPresentationController.h>
#import <UIKit/UIWindowScene.h>
NS_ASSUME_NONNULL_BEGIN
@class UITraitCollection;
API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR
@protocol UITraitDefinition <NSObject>
@property (class, nonatomic, readonly, copy) NSString *identifier;
@property (class, nonatomic, readonly, copy) NSString *name;
@property (class, nonatomic, readonly) BOOL affectsColorAppearance;
@end
typedef Class<UITraitDefinition> UITrait API_AVAILABLE(ios(17.0));
#define CERISE_TRAIT(name) UIKIT_EXTERN API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR @interface name : NSObject <UITraitDefinition> @end
CERISE_TRAIT(UITraitUserInterfaceIdiom)
CERISE_TRAIT(UITraitUserInterfaceStyle)
CERISE_TRAIT(UITraitLayoutDirection)
CERISE_TRAIT(UITraitDisplayScale)
CERISE_TRAIT(UITraitHorizontalSizeClass)
CERISE_TRAIT(UITraitVerticalSizeClass)
CERISE_TRAIT(UITraitPreferredContentSizeCategory)
CERISE_TRAIT(UITraitLegibilityWeight)
CERISE_TRAIT(UITraitAccessibilityContrast)
CERISE_TRAIT(UITraitUserInterfaceLevel)
CERISE_TRAIT(UITraitActiveAppearance)
CERISE_TRAIT(UITraitDisplayGamut)
UIKIT_EXTERN API_AVAILABLE(ios(26.0)) NS_SWIFT_UI_ACTOR @interface UITraitTabAccessoryEnvironment : NSObject <UITraitDefinition> @end
#undef CERISE_TRAIT
API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR
@protocol UITraitChangeRegistration <NSObject, NSCopying>
@end
typedef void (^UITraitChangeHandler)(id<UITraitEnvironment> traitEnvironment, UITraitCollection *previousCollection) API_AVAILABLE(ios(17.0));
API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR
@protocol UITraitChangeObservable
- (id<UITraitChangeRegistration>)registerForTraitChanges:(NSArray<UITrait> *)traits withHandler:(UITraitChangeHandler)handler NS_REFINED_FOR_SWIFT;
- (id<UITraitChangeRegistration>)registerForTraitChanges:(NSArray<UITrait> *)traits withTarget:(id)target action:(SEL)action NS_SWIFT_NAME(registerForTraitChanges(_:target:action:));
- (id<UITraitChangeRegistration>)registerForTraitChanges:(NSArray<UITrait> *)traits withAction:(SEL)action NS_SWIFT_NAME(registerForTraitChanges(_:action:));
- (void)unregisterForTraitChanges:(id<UITraitChangeRegistration>)registration;
@end
API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR
@protocol UIMutableTraits <NSObject>
@property (nonatomic) UIUserInterfaceIdiom userInterfaceIdiom;
@property (nonatomic) UIUserInterfaceStyle userInterfaceStyle;
@property (nonatomic) UITraitEnvironmentLayoutDirection layoutDirection;
@property (nonatomic) CGFloat displayScale;
@property (nonatomic) UIUserInterfaceSizeClass horizontalSizeClass;
@property (nonatomic) UIUserInterfaceSizeClass verticalSizeClass;
@property (nonatomic, copy) UIContentSizeCategory preferredContentSizeCategory;
@property (nonatomic) UILegibilityWeight legibilityWeight;
@property (nonatomic) UIAccessibilityContrast accessibilityContrast;
@property (nonatomic) UIUserInterfaceLevel userInterfaceLevel;
@end
API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR
@protocol UITraitOverrides <UIMutableTraits>
- (BOOL)containsTrait:(UITrait)trait;
- (void)removeTrait:(UITrait)trait;
@end
@interface UITraitCollection (UITraitTabAccessoryEnvironment)
@property (nonatomic, readonly) UITabAccessoryEnvironment tabAccessoryEnvironment API_AVAILABLE(ios(26.0));
@end
@interface UIView (UITraitChangeObservable) <UITraitChangeObservable>
@property (nonatomic, readonly) id<UITraitOverrides> traitOverrides API_AVAILABLE(ios(17.0));
- (void)updateTraitsIfNeeded API_AVAILABLE(ios(17.0));
@end
@interface UIViewController (UITraitChangeObservable) <UITraitChangeObservable>
@property (nonatomic, readonly) id<UITraitOverrides> traitOverrides API_AVAILABLE(ios(17.0));
- (void)updateTraitsIfNeeded API_AVAILABLE(ios(17.0));
@end
@interface UIPresentationController (UITraitChangeObservable) <UITraitChangeObservable>
@property (nonatomic, readonly) id<UITraitOverrides> traitOverrides API_AVAILABLE(ios(17.0));
@end
@interface UIWindowScene (UITraitChangeObservable) <UITraitChangeObservable>
@property (nonatomic, readonly) id<UITraitOverrides> traitOverrides API_AVAILABLE(ios(17.0));
@end
/* iOS 27.1's vertical bars: tab and tool bars that run down the leading or
   trailing edge of a window. */
typedef NS_ENUM(NSInteger, UIVerticalBarEdge) {
    UIVerticalBarEdgeUnspecified = 0,
    UIVerticalBarEdgeLeading = 1,
    UIVerticalBarEdgeTrailing = 2,
} API_AVAILABLE(ios(27.1));
typedef NS_ENUM(NSInteger, UIVerticalBarBehavior) {
    UIVerticalBarBehaviorAutomatic = 0,
    UIVerticalBarBehaviorDisabled = 1,
} API_AVAILABLE(ios(27.1));
typedef NS_ENUM(NSInteger, UIVerticalBarCompressionBehavior) {
    UIVerticalBarCompressionBehaviorAutomatic = 0,
    UIVerticalBarCompressionBehaviorPrefersBarItems = 1,
    UIVerticalBarCompressionBehaviorPrefersTabBar = 2,
} API_AVAILABLE(ios(27.1));
UIKIT_EXTERN API_AVAILABLE(ios(27.1)) NS_SWIFT_UI_ACTOR @interface UITraitVerticalBarEdge : NSObject <UITraitDefinition> @end
@interface UITraitCollection (UIVerticalBar)
@property (nonatomic, readonly) UIVerticalBarEdge verticalBarEdge API_AVAILABLE(ios(27.1));
@property (class, nonatomic, readonly) NSArray<UITrait> *systemTraitsAffectingVerticalBarEdge API_AVAILABLE(ios(27.1));
@end
@interface UIViewController (UIVerticalBar)
@property (nonatomic, readonly) UIVerticalBarBehavior preferredVerticalBarBehavior API_AVAILABLE(ios(27.1));
@property (nonatomic, readonly) UIVerticalBarCompressionBehavior preferredVerticalBarCompressionBehavior API_AVAILABLE(ios(27.1));
- (void)setNeedsUpdateOfVerticalBarConfiguration API_AVAILABLE(ios(27.1));
@end
NS_ASSUME_NONNULL_END
