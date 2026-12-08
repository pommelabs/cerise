/* cerise: CATransaction. */
#import <QuartzCore/CABase.h>
#import <Foundation/Foundation.h>
@class CAMediaTimingFunction;
NS_ASSUME_NONNULL_BEGIN
@interface CATransaction : NSObject
+ (void)begin;
+ (void)commit;
+ (void)flush;
+ (void)lock;
+ (void)unlock;
+ (CFTimeInterval)animationDuration;
+ (void)setAnimationDuration:(CFTimeInterval)dur;
+ (nullable CAMediaTimingFunction *)animationTimingFunction;
+ (void)setAnimationTimingFunction:(nullable CAMediaTimingFunction *)function;
+ (BOOL)disableActions;
+ (void)setDisableActions:(BOOL)flag;
+ (nullable void (^)(void))completionBlock;
+ (void)setCompletionBlock:(nullable void (^)(void))block;
+ (nullable id)valueForKey:(NSString *)key;
+ (void)setValue:(nullable id)anObject forKey:(NSString *)key;
@end
CA_EXTERN NSString * const kCATransactionAnimationDuration;
CA_EXTERN NSString * const kCATransactionDisableActions;
CA_EXTERN NSString * const kCATransactionAnimationTimingFunction;
CA_EXTERN NSString * const kCATransactionCompletionBlock API_AVAILABLE(ios(4.0));
NS_ASSUME_NONNULL_END
