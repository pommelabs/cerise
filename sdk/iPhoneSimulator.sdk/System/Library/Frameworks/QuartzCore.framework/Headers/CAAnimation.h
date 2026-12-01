/* cerise: CAAnimation. */
#ifndef CAANIMATION_H
#define CAANIMATION_H
#import <QuartzCore/CALayer.h>
#import <QuartzCore/CAFrameRateRange.h>
#import <QuartzCore/CAMediaTimingFunction.h>
#import <Foundation/Foundation.h>
@class NSArray, NSString, CAMediaTimingFunction, CAValueFunction;
@protocol CAAnimationDelegate;
NS_ASSUME_NONNULL_BEGIN
typedef NSString *CAAnimationCalculationMode NS_TYPED_ENUM;
typedef NSString *CAAnimationRotationMode NS_TYPED_ENUM;
typedef NSString *CATransitionType NS_TYPED_ENUM;
typedef NSString *CATransitionSubtype NS_TYPED_ENUM;
@interface CAAnimation : NSObject <NSSecureCoding, NSCopying, CAMediaTiming, CAAction>
+ (instancetype)animation;
+ (nullable id)defaultValueForKey:(NSString *)key;
- (BOOL)shouldArchiveValueForKey:(NSString *)key;
@property (nullable, strong) CAMediaTimingFunction *timingFunction;
@property (nullable, strong) id <CAAnimationDelegate> delegate;
@property (getter=isRemovedOnCompletion) BOOL removedOnCompletion;
@property CAFrameRateRange preferredFrameRateRange;
@end
@protocol CAAnimationDelegate <NSObject>
@optional
- (void)animationDidStart:(CAAnimation *)anim;
- (void)animationDidStop:(CAAnimation *)anim finished:(BOOL)flag;
@end
@interface CAPropertyAnimation : CAAnimation
+ (instancetype)animationWithKeyPath:(nullable NSString *)path;
@property (nullable, copy) NSString *keyPath;
@property (getter=isAdditive) BOOL additive;
@property (getter=isCumulative) BOOL cumulative;
@property (nullable, strong) CAValueFunction *valueFunction;
@end
@interface CABasicAnimation : CAPropertyAnimation
@property (nullable, strong) id fromValue;
@property (nullable, strong) id toValue;
@property (nullable, strong) id byValue;
@end
@interface CAKeyframeAnimation : CAPropertyAnimation
@property (nullable, copy) NSArray *values;
@property (nullable) CGPathRef path;
@property (nullable, copy) NSArray<NSNumber *> *keyTimes;
@property (nullable, copy) NSArray<CAMediaTimingFunction *> *timingFunctions;
@property (copy) CAAnimationCalculationMode calculationMode;
@property (nullable, copy) NSArray<NSNumber *> *tensionValues;
@property (nullable, copy) NSArray<NSNumber *> *continuityValues;
@property (nullable, copy) NSArray<NSNumber *> *biasValues;
@property (nullable, copy) CAAnimationRotationMode rotationMode;
@end
CA_EXTERN CAAnimationCalculationMode const kCAAnimationLinear;
CA_EXTERN CAAnimationCalculationMode const kCAAnimationDiscrete;
CA_EXTERN CAAnimationCalculationMode const kCAAnimationPaced;
CA_EXTERN CAAnimationCalculationMode const kCAAnimationCubic;
CA_EXTERN CAAnimationCalculationMode const kCAAnimationCubicPaced;
CA_EXTERN CAAnimationRotationMode const kCAAnimationRotateAuto;
CA_EXTERN CAAnimationRotationMode const kCAAnimationRotateAutoReverse;
@interface CASpringAnimation : CABasicAnimation
- (instancetype)initWithPerceptualDuration:(CFTimeInterval)perceptualDuration bounce:(CGFloat)bounce;
@property CGFloat mass;
@property CGFloat stiffness;
@property CGFloat damping;
@property CGFloat initialVelocity;
@property BOOL allowsOverdamping;
@property (readonly) CFTimeInterval settlingDuration;
@property (readonly) CFTimeInterval perceptualDuration;
@property (readonly) CGFloat bounce;
@end
@interface CATransition : CAAnimation
@property (copy) CATransitionType type;
@property (nullable, copy) CATransitionSubtype subtype;
@property float startProgress;
@property float endProgress;
@end
CA_EXTERN CATransitionType const kCATransitionFade;
CA_EXTERN CATransitionType const kCATransitionMoveIn;
CA_EXTERN CATransitionType const kCATransitionPush;
CA_EXTERN CATransitionType const kCATransitionReveal;
CA_EXTERN CATransitionSubtype const kCATransitionFromRight;
CA_EXTERN CATransitionSubtype const kCATransitionFromLeft;
CA_EXTERN CATransitionSubtype const kCATransitionFromTop;
CA_EXTERN CATransitionSubtype const kCATransitionFromBottom;
@interface CAAnimationGroup : CAAnimation
@property (nullable, copy) NSArray<CAAnimation *> *animations;
@end
NS_ASSUME_NONNULL_END
#endif
