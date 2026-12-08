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
    UIKeyboardHIDUsageKeyboardCapsLock = 57,
    UIKeyboardHIDUsageKeyboardF1 = 58,
    UIKeyboardHIDUsageKeyboardF2 = 59,
    UIKeyboardHIDUsageKeyboardF3 = 60,
    UIKeyboardHIDUsageKeyboardF4 = 61,
    UIKeyboardHIDUsageKeyboardF5 = 62,
    UIKeyboardHIDUsageKeyboardF6 = 63,
    UIKeyboardHIDUsageKeyboardF7 = 64,
    UIKeyboardHIDUsageKeyboardF8 = 65,
    UIKeyboardHIDUsageKeyboardF9 = 66,
    UIKeyboardHIDUsageKeyboardF10 = 67,
    UIKeyboardHIDUsageKeyboardF11 = 68,
    UIKeyboardHIDUsageKeyboardF12 = 69,
    UIKeyboardHIDUsageKeyboardPageUp = 75,
    UIKeyboardHIDUsageKeyboardPageDown = 78,
    UIKeyboardHIDUsageKeyboardHome = 74,
    UIKeyboardHIDUsageKeyboardEnd = 77,
    UIKeyboardHIDUsageKeyboardDeleteForward = 76,
    UIKeyboardHIDUsageKeyboardLeftControl = 224,
    UIKeyboardHIDUsageKeyboardLeftShift = 225,
    UIKeyboardHIDUsageKeyboardLeftAlt = 226,
    UIKeyboardHIDUsageKeyboardLeftGUI = 227,
    UIKeyboardHIDUsageKeyboardRightControl = 228,
    UIKeyboardHIDUsageKeyboardRightShift = 229,
    UIKeyboardHIDUsageKeyboardRightAlt = 230,
    UIKeyboardHIDUsageKeyboardRightGUI = 231,
};
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.4))
@interface UIKey : NSObject <NSCopying, NSCoding>
@property (nonatomic, readonly) NSString *characters;
@property (nonatomic, readonly) NSString *charactersIgnoringModifiers;
@property (nonatomic, readonly) UIKeyModifierFlags modifierFlags;
@property (nonatomic, readonly) UIKeyboardHIDUsage keyCode;
@end
NS_ASSUME_NONNULL_END
