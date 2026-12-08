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
@property CAFrameRateRange preferredFrameRateRange API_AVAILABLE(ios(15.0));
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
CA_EXTERN CAAnimationCalculationMode const kCAAnimationLinear NS_SWIFT_NAME(CAAnimationCalculationMode.linear);
CA_EXTERN CAAnimationCalculationMode const kCAAnimationDiscrete NS_SWIFT_NAME(CAAnimationCalculationMode.discrete);
CA_EXTERN CAAnimationCalculationMode const kCAAnimationPaced NS_SWIFT_NAME(CAAnimationCalculationMode.paced);
CA_EXTERN CAAnimationCalculationMode const kCAAnimationCubic NS_SWIFT_NAME(CAAnimationCalculationMode.cubic) API_AVAILABLE(ios(4.0));
CA_EXTERN CAAnimationCalculationMode const kCAAnimationCubicPaced NS_SWIFT_NAME(CAAnimationCalculationMode.cubicPaced) API_AVAILABLE(ios(4.0));
CA_EXTERN CAAnimationRotationMode const kCAAnimationRotateAuto NS_SWIFT_NAME(CAAnimationRotationMode.rotateAuto);
CA_EXTERN CAAnimationRotationMode const kCAAnimationRotateAutoReverse NS_SWIFT_NAME(CAAnimationRotationMode.rotateAutoReverse);
API_AVAILABLE(ios(9.0))
@interface CASpringAnimation : CABasicAnimation
- (instancetype)initWithPerceptualDuration:(CFTimeInterval)perceptualDuration bounce:(CGFloat)bounce API_AVAILABLE(ios(17.0));
@property CGFloat mass;
@property CGFloat stiffness;
@property CGFloat damping;
@property CGFloat initialVelocity;
@property BOOL allowsOverdamping API_AVAILABLE(ios(17.0));
@property (readonly) CFTimeInterval settlingDuration;
@property (readonly) CFTimeInterval perceptualDuration API_AVAILABLE(ios(17.0));
@property (readonly) CGFloat bounce API_AVAILABLE(ios(17.0));
@end
@interface CATransition : CAAnimation
@property (copy) CATransitionType type;
@property (nullable, copy) CATransitionSubtype subtype;
@property float startProgress;
@property float endProgress;
@end
CA_EXTERN CATransitionType const kCATransitionFade NS_SWIFT_NAME(CATransitionType.fade);
CA_EXTERN CATransitionType const kCATransitionMoveIn NS_SWIFT_NAME(CATransitionType.moveIn);
CA_EXTERN CATransitionType const kCATransitionPush NS_SWIFT_NAME(CATransitionType.push);
CA_EXTERN CATransitionType const kCATransitionReveal NS_SWIFT_NAME(CATransitionType.reveal);
CA_EXTERN CATransitionSubtype const kCATransitionFromRight NS_SWIFT_NAME(CATransitionSubtype.fromRight);
CA_EXTERN CATransitionSubtype const kCATransitionFromLeft NS_SWIFT_NAME(CATransitionSubtype.fromLeft);
CA_EXTERN CATransitionSubtype const kCATransitionFromTop NS_SWIFT_NAME(CATransitionSubtype.fromTop);
CA_EXTERN CATransitionSubtype const kCATransitionFromBottom NS_SWIFT_NAME(CATransitionSubtype.fromBottom);
@interface CAAnimationGroup : CAAnimation
@property (nullable, copy) NSArray<CAAnimation *> *animations;
@end
NS_ASSUME_NONNULL_END
#endif
