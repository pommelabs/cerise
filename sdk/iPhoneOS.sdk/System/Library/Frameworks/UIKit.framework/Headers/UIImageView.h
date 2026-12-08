/* cerise: UIImageView. */
#import <Foundation/Foundation.h>
#import <UIKit/UIView.h>
#import <UIKit/UIImage.h>
#import <Symbols/Symbols.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage, UIImageSymbolConfiguration;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIImageView : UIView
- (instancetype)initWithImage:(nullable UIImage *)image;
- (instancetype)initWithImage:(nullable UIImage *)image highlightedImage:(nullable UIImage *)highlightedImage;
@property (nullable, nonatomic, strong) UIImage *image;
@property (nullable, nonatomic, strong) UIImage *highlightedImage;
@property (nullable, nonatomic, strong) UIImageSymbolConfiguration *preferredSymbolConfiguration API_AVAILABLE(ios(13.0));
@property (nonatomic, getter=isUserInteractionEnabled) BOOL userInteractionEnabled;
@property (nonatomic, getter=isHighlighted) BOOL highlighted;
@property (nullable, nonatomic, copy) NSArray<UIImage *> *animationImages;
@property (nullable, nonatomic, copy) NSArray<UIImage *> *highlightedAnimationImages;
@property (nonatomic) NSTimeInterval animationDuration;
@property (nonatomic) NSInteger animationRepeatCount;
@property (null_resettable, nonatomic, strong) UIColor *tintColor API_AVAILABLE(ios(7.0));
- (void)startAnimating;
- (void)stopAnimating;
@property (nonatomic, readonly, getter=isAnimating) BOOL animating;
@property (nonatomic) BOOL adjustsImageWhenAncestorFocused;
@property (nonatomic, readonly, strong) UILayoutGuide *focusedFrameGuide;
@property (nonatomic, readonly) UIImageDynamicRange imageDynamicRange API_AVAILABLE(ios(17.0));
@property (nonatomic) UIImageDynamicRange preferredImageDynamicRange API_AVAILABLE(ios(17.0));
@end

/* Symbol effects. Swift code uses the generic methods in the UIKit overlay,
   which take Symbols' effect values. */
UIKIT_EXTERN API_AVAILABLE(ios(17.0)) NS_SWIFT_UI_ACTOR NS_REFINED_FOR_SWIFT
@interface UISymbolEffectCompletionContext : NSObject
@property (nonatomic, readonly, getter=isFinished) BOOL finished;
@property (nonatomic, weak, readonly, nullable) id sender;
@property (nonatomic, readonly, nullable) NSSymbolEffect *effect;
@property (nonatomic, readonly, nullable) NSSymbolContentTransition *contentTransition;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
typedef void (^UISymbolEffectCompletion)(UISymbolEffectCompletionContext *context) API_AVAILABLE(ios(17.0)) NS_REFINED_FOR_SWIFT;

@interface UIImageView (UISymbolEffects)
- (void)addSymbolEffect:(NSSymbolEffect *)symbolEffect API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__addSymbolEffect(_:));
- (void)addSymbolEffect:(NSSymbolEffect *)symbolEffect options:(NSSymbolEffectOptions *)options API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__addSymbolEffect(_:options:));
- (void)addSymbolEffect:(NSSymbolEffect *)symbolEffect options:(NSSymbolEffectOptions *)options animated:(BOOL)animated API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__addSymbolEffect(_:options:animated:));
- (void)addSymbolEffect:(NSSymbolEffect *)symbolEffect options:(NSSymbolEffectOptions *)options animated:(BOOL)animated completion:(nullable UISymbolEffectCompletion)completionHandler API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__addSymbolEffect(_:options:animated:completion:));
- (void)removeSymbolEffectOfType:(NSSymbolEffect *)symbolEffect API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__removeSymbolEffect(ofType:));
- (void)removeSymbolEffectOfType:(NSSymbolEffect *)symbolEffect options:(NSSymbolEffectOptions *)options API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__removeSymbolEffect(ofType:options:));
- (void)removeSymbolEffectOfType:(NSSymbolEffect *)symbolEffect options:(NSSymbolEffectOptions *)options animated:(BOOL)animated API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__removeSymbolEffect(ofType:options:animated:));
- (void)removeSymbolEffectOfType:(NSSymbolEffect *)symbolEffect options:(NSSymbolEffectOptions *)options animated:(BOOL)animated completion:(nullable UISymbolEffectCompletion)completionHandler API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__removeSymbolEffect(ofType:options:animated:completion:));
- (void)setSymbolImage:(UIImage *)symbolImage withContentTransition:(NSSymbolContentTransition *)transition API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__setSymbolImage(_:withContentTransition:));
- (void)setSymbolImage:(UIImage *)symbolImage withContentTransition:(NSSymbolContentTransition *)transition options:(NSSymbolEffectOptions *)options API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__setSymbolImage(_:withContentTransition:options:));
- (void)setSymbolImage:(UIImage *)symbolImage withContentTransition:(NSSymbolContentTransition *)transition options:(NSSymbolEffectOptions *)options completion:(nullable UISymbolEffectCompletion)completionHandler API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__setSymbolImage(_:withContentTransition:options:completion:));
- (void)removeAllSymbolEffects API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__removeAllSymbolEffects());
- (void)removeAllSymbolEffectsWithOptions:(NSSymbolEffectOptions *)options API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__removeAllSymbolEffects(options:));
- (void)removeAllSymbolEffectsWithOptions:(NSSymbolEffectOptions *)options animated:(BOOL)animated API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(__removeAllSymbolEffects(options:animated:));
@end
NS_ASSUME_NONNULL_END
