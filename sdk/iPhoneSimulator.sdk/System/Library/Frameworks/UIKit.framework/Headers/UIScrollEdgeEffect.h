/* cerise: UIScrollEdgeEffect. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIScrollView.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN API_AVAILABLE(ios(26.0)) NS_SWIFT_UI_ACTOR
@interface UIScrollEdgeEffectStyle : NSObject
@property (class, nonatomic, readonly) UIScrollEdgeEffectStyle *automaticStyle;
@property (class, nonatomic, readonly) UIScrollEdgeEffectStyle *softStyle;
@property (class, nonatomic, readonly) UIScrollEdgeEffectStyle *hardStyle;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
UIKIT_EXTERN API_AVAILABLE(ios(26.0)) NS_SWIFT_UI_ACTOR
@interface UIScrollEdgeEffect : NSObject
@property (nonatomic, strong) UIScrollEdgeEffectStyle *style;
@property (nonatomic, getter=isHidden) BOOL hidden;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
@interface UIScrollView (UIScrollEdgeEffect)
@property (nonatomic, readonly, strong) UIScrollEdgeEffect *topEdgeEffect API_AVAILABLE(ios(26.0));
@property (nonatomic, readonly, strong) UIScrollEdgeEffect *leftEdgeEffect API_AVAILABLE(ios(26.0));
@property (nonatomic, readonly, strong) UIScrollEdgeEffect *bottomEdgeEffect API_AVAILABLE(ios(26.0));
@property (nonatomic, readonly, strong) UIScrollEdgeEffect *rightEdgeEffect API_AVAILABLE(ios(26.0));
@end
NS_ASSUME_NONNULL_END
