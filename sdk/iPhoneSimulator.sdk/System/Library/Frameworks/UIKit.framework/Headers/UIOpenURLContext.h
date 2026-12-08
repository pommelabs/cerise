/* cerise: UIOpenURLContext. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
@class UISceneOpenURLOptions;
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
API_AVAILABLE(ios(13.0))
@interface UIOpenURLContext : NSObject
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@property (nonatomic, readonly, copy) NSURL *URL;
@property (nonatomic, readonly, strong) UISceneOpenURLOptions *options;
@end
NS_ASSUME_NONNULL_END
