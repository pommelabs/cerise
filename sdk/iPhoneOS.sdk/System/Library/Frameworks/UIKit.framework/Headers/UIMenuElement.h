/* cerise: UIMenuElement. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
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
@interface UIMenuElement : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly) NSString *title;
@property (nonatomic, nullable, copy) NSString *subtitle;
@property (nonatomic, nullable, readonly) UIImage *image;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@end
NS_ASSUME_NONNULL_END
