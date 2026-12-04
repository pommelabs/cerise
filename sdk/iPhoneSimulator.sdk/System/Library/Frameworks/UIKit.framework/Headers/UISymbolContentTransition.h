/* cerise: UISymbolContentTransition, from Apple's documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <Symbols/Symbols.h>
NS_ASSUME_NONNULL_BEGIN
UIKIT_EXTERN API_AVAILABLE(ios(26.0)) NS_SWIFT_UI_ACTOR
@interface UISymbolContentTransition : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, strong) NSSymbolContentTransition *contentTransition;
@property (nonatomic, readonly, strong) NSSymbolEffectOptions *options;
+ (instancetype)transitionWithContentTransition:(NSSymbolContentTransition *)contentTransition;
+ (instancetype)transitionWithContentTransition:(NSSymbolContentTransition *)contentTransition options:(NSSymbolEffectOptions *)options;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
