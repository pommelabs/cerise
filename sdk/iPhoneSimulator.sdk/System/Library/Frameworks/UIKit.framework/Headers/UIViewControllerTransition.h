/* cerise: UIViewControllerTransition. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIViewController.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN API_AVAILABLE(ios(18.0)) NS_SWIFT_UI_ACTOR
@interface UIViewControllerTransition : NSObject
+ (instancetype)coverVerticalTransition;
+ (instancetype)flipHorizontalTransition;
+ (instancetype)crossDissolveTransition;
+ (instancetype)partialCurlTransition;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
@interface UIViewController (UIViewControllerTransition)
@property (nonatomic, strong, nullable) UIViewControllerTransition *preferredTransition API_AVAILABLE(ios(18.0));
@end
NS_ASSUME_NONNULL_END
