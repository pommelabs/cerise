/* cerise: UIStoryboard. Written from Apple's UIStoryboard documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
@class UIViewController, NSCoder;
NS_ASSUME_NONNULL_BEGIN
typedef UIViewController * _Nullable (^UIStoryboardViewControllerCreator)(NSCoder *coder);
UIKIT_EXTERN API_AVAILABLE(ios(5.0))
@interface UIStoryboard : NSObject
+ (UIStoryboard *)storyboardWithName:(NSString *)name bundle:(nullable NSBundle *)storyboardBundleOrNil;
- (nullable __kindof UIViewController *)instantiateInitialViewController;
- (nullable __kindof UIViewController *)instantiateInitialViewControllerWithCreator:(nullable UIStoryboardViewControllerCreator)block API_AVAILABLE(ios(13.0));
- (__kindof UIViewController *)instantiateViewControllerWithIdentifier:(NSString *)identifier;
- (__kindof UIViewController *)instantiateViewControllerWithIdentifier:(NSString *)identifier creator:(nullable UIStoryboardViewControllerCreator)block API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
