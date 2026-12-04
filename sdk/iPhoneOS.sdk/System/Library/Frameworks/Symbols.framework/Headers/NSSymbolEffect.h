/* cerise: symbol effect options and content transitions, from Apple's documentation. */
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
