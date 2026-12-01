#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@interface UIScreen : NSObject
@property (class, nonatomic, readonly) UIScreen *mainScreen;
@property (nonatomic, readonly) CGRect bounds;
@property (nonatomic, readonly) CGFloat scale;
@end
NS_ASSUME_NONNULL_END
