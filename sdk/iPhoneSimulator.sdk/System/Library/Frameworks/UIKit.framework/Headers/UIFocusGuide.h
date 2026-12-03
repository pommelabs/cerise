/* cerise: UIFocusGuide, an invisible layout guide that redirects focus
   to other items. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UILayoutGuide.h>
#import <UIKit/UIFocus.h>
NS_ASSUME_NONNULL_BEGIN
@class UIView;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIFocusGuide : UILayoutGuide
@property (nonatomic, getter=isEnabled) BOOL enabled;
@property (nonatomic, copy) NSArray<id<UIFocusEnvironment>> *preferredFocusEnvironments;
@property (nonatomic, weak, nullable) UIView *preferredFocusedView API_DEPRECATED_WITH_REPLACEMENT("preferredFocusEnvironments", ios(9.0, 10.0));
@end
NS_ASSUME_NONNULL_END
