#import <UIKit/UIKitDefines.h>
typedef struct UIEdgeInsets { CGFloat top, left, bottom, right; } UIEdgeInsets;
UIKIT_STATIC_INLINE UIEdgeInsets UIEdgeInsetsMake(CGFloat top, CGFloat left, CGFloat bottom, CGFloat right) {
    UIEdgeInsets i = {top, left, bottom, right}; return i;
}
UIKIT_EXTERN const UIEdgeInsets UIEdgeInsetsZero;
