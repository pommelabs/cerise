/* cerise: CPGridButton, a button in a CarPlay grid. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKit.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(12.0))
@interface CPGridButton : NSObject <NSSecureCoding>
- (instancetype)initWithTitleVariants:(NSArray<NSString *> *)titleVariants image:(UIImage *)image handler:(void (^_Nullable)(CPGridButton *barButton))handler NS_DESIGNATED_INITIALIZER;
@property (nonatomic, assign, getter=isEnabled) BOOL enabled;
@property (nonatomic, readonly) UIImage *image;
@property (nonatomic, readonly) NSArray<NSString *> *titleVariants;
- (void)updateTitleVariants:(NSArray<NSString *> *)titleVariants API_AVAILABLE(ios(26.0));
- (void)updateImage:(UIImage *)image API_AVAILABLE(ios(26.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
