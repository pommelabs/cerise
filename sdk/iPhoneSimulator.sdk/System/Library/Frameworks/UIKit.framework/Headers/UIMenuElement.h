/* cerise: UIMenuElement. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIAccessibility.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage;
typedef NS_ENUM(NSInteger, UIMenuElementState) {
    UIMenuElementStateOff = 0,
    UIMenuElementStateOn = 1,
    UIMenuElementStateMixed = 2,
};
typedef NS_OPTIONS(NSUInteger, UIMenuElementAttributes) {
    UIMenuElementAttributesDisabled = 1,
    UIMenuElementAttributesDestructive = 2,
    UIMenuElementAttributesHidden = 4,
    UIMenuElementAttributesKeepsMenuPresented = 8,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UIMenuElement : NSObject <NSCopying, NSSecureCoding, UIAccessibilityIdentification>
@property (nonatomic, readonly) NSString *title;
@property (nonatomic, nullable, copy) NSString *subtitle API_AVAILABLE(ios(15.0));
@property (nonatomic, nullable, readonly) UIImage *image;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@end
/* From Apple's public documentation of UIDeferredMenuElement. */
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.0))
@interface UIDeferredMenuElement : UIMenuElement
+ (instancetype)elementWithProvider:(void (^)(void (^completion)(NSArray<UIMenuElement *> *elements)))elementProvider NS_SWIFT_NAME(init(_:));
+ (instancetype)elementWithUncachedProvider:(void (^)(void (^completion)(NSArray<UIMenuElement *> *elements)))elementProvider NS_SWIFT_NAME(uncached(_:)) API_AVAILABLE(ios(15.0));
@end
NS_ASSUME_NONNULL_END
