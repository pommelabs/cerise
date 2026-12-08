/* cerise: UICommand. */
#import <Foundation/Foundation.h>
#import <UIKit/UIMenuElement.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage;
typedef NS_OPTIONS(NSInteger, UIKeyModifierFlags) {
    UIKeyModifierAlphaShift = 0x10000,
    UIKeyModifierShift = 0x20000,
    UIKeyModifierControl = 0x40000,
    UIKeyModifierAlternate = 0x80000,
    UIKeyModifierCommand = 0x100000,
    UIKeyModifierNumericPad = 0x200000,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UICommandAlternate : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly) NSString *title;
@property (nonatomic, readonly) SEL action;
@property (nonatomic, readonly) UIKeyModifierFlags modifierFlags;
+ (instancetype)alternateWithTitle:(NSString *)title action:(SEL)action modifierFlags:(UIKeyModifierFlags)modifierFlags;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UICommand : UIMenuElement
@property (nonatomic, copy) NSString *title;
@property (nullable, nonatomic, copy) UIImage *image;
@property (nullable, nonatomic, copy) NSString *discoverabilityTitle;
@property (nonatomic, readonly) SEL action;
@property (nullable, nonatomic, readonly) id propertyList;
@property (nonatomic) UIMenuElementAttributes attributes;
@property (nonatomic) UIMenuElementState state;
@property (nonatomic, readonly) NSArray<UICommandAlternate *> *alternates;
+ (instancetype)commandWithTitle:(NSString *)title image:(nullable UIImage *)image action:(SEL)action propertyList:(nullable id)propertyList NS_REFINED_FOR_SWIFT;
+ (instancetype)commandWithTitle:(NSString *)title image:(nullable UIImage *)image action:(SEL)action propertyList:(nullable id)propertyList alternates:(NSArray<UICommandAlternate *> *)alternates NS_REFINED_FOR_SWIFT;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@end
UIKIT_EXTERN NSString *const UICommandTagShare API_AVAILABLE(ios(13.0));
NS_ASSUME_NONNULL_END
