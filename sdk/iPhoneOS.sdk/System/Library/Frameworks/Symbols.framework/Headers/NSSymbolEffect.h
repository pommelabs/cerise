/* cerise: symbol effect options, the symbol effects, and content transitions,
   from Apple's documentation. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(17.0))
@interface NSSymbolEffectOptions : NSObject <NSCopying, NSSecureCoding>
+ (instancetype)options NS_SWIFT_NAME(__options());
+ (instancetype)optionsWithRepeating NS_SWIFT_NAME(__optionsWithRepeating());
- (instancetype)optionsWithRepeating NS_SWIFT_NAME(withRepeating());
+ (instancetype)optionsWithNonRepeating NS_SWIFT_NAME(__optionsWithNonRepeating());
- (instancetype)optionsWithNonRepeating NS_SWIFT_NAME(withNonRepeating());
+ (instancetype)optionsWithRepeatCount:(NSInteger)count NS_SWIFT_NAME(__options(repeatCount:));
- (instancetype)optionsWithRepeatCount:(NSInteger)count NS_SWIFT_NAME(withRepeatCount(_:));
+ (instancetype)optionsWithSpeed:(double)speed NS_SWIFT_NAME(__options(speed:));
- (instancetype)optionsWithSpeed:(double)speed NS_SWIFT_NAME(withSpeed(_:));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolEffect : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolBounceEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
+ (instancetype)bounceUpEffect NS_SWIFT_NAME(__bounceUp());
+ (instancetype)bounceDownEffect NS_SWIFT_NAME(__bounceDown());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolPulseEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolScaleEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
+ (instancetype)scaleUpEffect NS_SWIFT_NAME(__scaleUp());
+ (instancetype)scaleDownEffect NS_SWIFT_NAME(__scaleDown());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolVariableColorEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
- (instancetype)effectWithIterative NS_SWIFT_NAME(withIterative());
- (instancetype)effectWithCumulative NS_SWIFT_NAME(withCumulative());
- (instancetype)effectWithReversing NS_SWIFT_NAME(withReversing());
- (instancetype)effectWithNonReversing NS_SWIFT_NAME(withNonReversing());
- (instancetype)effectWithHideInactiveLayers NS_SWIFT_NAME(withHideInactiveLayers());
- (instancetype)effectWithDimInactiveLayers NS_SWIFT_NAME(withDimInactiveLayers());
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolAppearEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
+ (instancetype)appearUpEffect NS_SWIFT_NAME(__up());
+ (instancetype)appearDownEffect NS_SWIFT_NAME(__down());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolDisappearEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
+ (instancetype)disappearUpEffect NS_SWIFT_NAME(__up());
+ (instancetype)disappearDownEffect NS_SWIFT_NAME(__down());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(18.0))
@interface NSSymbolWiggleEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
+ (instancetype)wiggleUpEffect NS_SWIFT_NAME(__up());
+ (instancetype)wiggleDownEffect NS_SWIFT_NAME(__down());
+ (instancetype)wiggleLeftEffect NS_SWIFT_NAME(__left());
+ (instancetype)wiggleRightEffect NS_SWIFT_NAME(__right());
+ (instancetype)wiggleForwardEffect NS_SWIFT_NAME(__forward());
+ (instancetype)wiggleBackwardEffect NS_SWIFT_NAME(__backward());
+ (instancetype)wiggleClockwiseEffect NS_SWIFT_NAME(__clockwise());
+ (instancetype)wiggleCounterClockwiseEffect NS_SWIFT_NAME(__counterClockwise());
+ (instancetype)wiggleCustomAngleEffect:(double)angle NS_SWIFT_NAME(__customAngle(_:));
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(18.0))
@interface NSSymbolRotateEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
+ (instancetype)rotateClockwiseEffect NS_SWIFT_NAME(__clockwise());
+ (instancetype)rotateCounterClockwiseEffect NS_SWIFT_NAME(__counterClockwise());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(18.0))
@interface NSSymbolBreatheEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
+ (instancetype)breathePlainEffect NS_SWIFT_NAME(__plain());
+ (instancetype)breathePulseEffect NS_SWIFT_NAME(__pulse());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(26.0))
@interface NSSymbolDrawOnEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
- (instancetype)effectWithIndividually NS_SWIFT_NAME(withIndividually());
@end
API_AVAILABLE(ios(26.0))
@interface NSSymbolDrawOffEffect : NSSymbolEffect
+ (instancetype)effect NS_SWIFT_NAME(__effect());
- (instancetype)effectWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)effectWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
- (instancetype)effectWithIndividually NS_SWIFT_NAME(withIndividually());
- (instancetype)effectWithReversed NS_SWIFT_NAME(withReversed());
- (instancetype)effectWithNonReversed NS_SWIFT_NAME(withNonReversed());
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolContentTransition : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(17.0))
@interface NSSymbolReplaceContentTransition : NSSymbolContentTransition
+ (instancetype)transition NS_SWIFT_NAME(__transition());
+ (instancetype)replaceDownUpTransition NS_SWIFT_NAME(__replaceDownUp());
+ (instancetype)replaceUpUpTransition NS_SWIFT_NAME(__replaceUpUp());
+ (instancetype)replaceOffUpTransition NS_SWIFT_NAME(__replaceOffUp());
- (instancetype)transitionWithByLayer NS_SWIFT_NAME(withByLayer());
- (instancetype)transitionWithWholeSymbol NS_SWIFT_NAME(withWholeSymbol());
@end
API_AVAILABLE(ios(18.0))
@interface NSSymbolAutomaticContentTransition : NSSymbolContentTransition
+ (instancetype)transition NS_SWIFT_NAME(__transition());
@end
NS_ASSUME_NONNULL_END
