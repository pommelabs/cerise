/* cerise: UIMenu. */
#import <Foundation/Foundation.h>
#import <UIKit/UIMenuElement.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *UIMenuIdentifier NS_TYPED_EXTENSIBLE_ENUM;
typedef NS_OPTIONS(NSUInteger, UIMenuOptions) {
    UIMenuOptionsDisplayInline = 1,
    UIMenuOptionsDestructive = 2,
    UIMenuOptionsSingleSelection = 32,
    UIMenuOptionsDisplayAsPalette = 0x80,
};
typedef NS_ENUM(NSInteger, UIMenuElementSize) {
    UIMenuElementSizeSmall = 0,
    UIMenuElementSizeMedium = 1,
    UIMenuElementSizeLarge = 2,
    UIMenuElementSizeAutomatic API_AVAILABLE(ios(17.0)) = -1,
} NS_SWIFT_NAME(UIMenu.ElementSize) API_AVAILABLE(ios(16.0));
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIMenu : UIMenuElement
@property (nonatomic, readonly) UIMenuIdentifier identifier;
@property (nonatomic, readonly) UIMenuOptions options;
@property (nonatomic, readonly) NSArray<UIMenuElement *> *children;
@property (nonatomic) UIMenuElementSize preferredElementSize API_AVAILABLE(ios(16.0));
@property (nonatomic, readonly, nullable) NSArray<UIMenuElement *> *selectedElements API_AVAILABLE(ios(17.0));
+ (UIMenu *)menuWithChildren:(NSArray<UIMenuElement *> *)children NS_REFINED_FOR_SWIFT;
+ (UIMenu *)menuWithTitle:(NSString *)title children:(NSArray<UIMenuElement *> *)children NS_REFINED_FOR_SWIFT;
+ (UIMenu *)menuWithTitle:(NSString *)title image:(nullable UIImage *)image identifier:(nullable UIMenuIdentifier)identifier options:(UIMenuOptions)options children:(NSArray<UIMenuElement *> *)children NS_REFINED_FOR_SWIFT;
- (UIMenu *)menuByReplacingChildren:(NSArray<UIMenuElement *> *)newChildren;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
