/* cerise: UIKey. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UICommand.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIKeyboardHIDUsage) {
    UIKeyboardHIDUsageKeyboardA = 4,
    UIKeyboardHIDUsageKeyboardReturnOrEnter = 40,
    UIKeyboardHIDUsageKeyboardEscape = 41,
    UIKeyboardHIDUsageKeyboardDeleteOrBackspace = 42,
    UIKeyboardHIDUsageKeyboardTab = 43,
    UIKeyboardHIDUsageKeyboardSpacebar = 44,
    UIKeyboardHIDUsageKeyboardRightArrow = 79,
    UIKeyboardHIDUsageKeyboardLeftArrow = 80,
    UIKeyboardHIDUsageKeyboardDownArrow = 81,
    UIKeyboardHIDUsageKeyboardUpArrow = 82,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIKey : NSObject <NSCopying, NSCoding>
@property (nonatomic, readonly) NSString *characters;
@property (nonatomic, readonly) NSString *charactersIgnoringModifiers;
@property (nonatomic, readonly) UIKeyModifierFlags modifierFlags;
@property (nonatomic, readonly) UIKeyboardHIDUsage keyCode;
@end
NS_ASSUME_NONNULL_END
