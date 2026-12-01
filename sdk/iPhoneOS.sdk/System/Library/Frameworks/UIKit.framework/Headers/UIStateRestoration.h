/* cerise: UIStateRestoration. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIView, UIViewController;
@protocol UIObjectRestoration;
UIKIT_EXTERN NSString *const UIStateRestorationViewControllerStoryboardKey;
UIKIT_EXTERN NSString *const UIApplicationStateRestorationBundleVersionKey;
UIKIT_EXTERN NSString *const UIApplicationStateRestorationUserInterfaceIdiomKey;
UIKIT_EXTERN NSString *const UIApplicationStateRestorationTimestampKey;
UIKIT_EXTERN NSString *const UIApplicationStateRestorationSystemVersionKey;
NS_SWIFT_UI_ACTOR
@protocol UIViewControllerRestoration
+ (nullable UIViewController *)viewControllerWithRestorationIdentifierPath:(NSArray<NSString *> *)identifierComponents coder:(NSCoder *)coder;
@end
NS_SWIFT_UI_ACTOR
@protocol UIStateRestoring <NSObject>
@optional
@property (nonatomic, readonly, nullable) id<UIStateRestoring> restorationParent;
@property (nonatomic, readonly, nullable) Class<UIObjectRestoration> objectRestorationClass;
- (void)encodeRestorableStateWithCoder:(NSCoder *)coder;
- (void)decodeRestorableStateWithCoder:(NSCoder *)coder;
- (void)applicationFinishedRestoringState;
@end
NS_SWIFT_UI_ACTOR
@protocol UIObjectRestoration
+ (nullable id<UIStateRestoring>)objectWithRestorationIdentifierPath:(NSArray<NSString *> *)identifierComponents coder:(NSCoder *)coder;
@end
NS_ASSUME_NONNULL_END
