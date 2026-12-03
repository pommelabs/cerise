/* cerise: CIColor, a colour value used by Core Image filters. */
#import <CoreImage/CoreImageDefines.h>
NS_ASSUME_NONNULL_BEGIN
CORE_IMAGE_EXPORT API_AVAILABLE(ios(5.0))
@interface CIColor : NSObject <NSSecureCoding, NSCopying>
+ (instancetype)colorWithCGColor:(CGColorRef)c;
+ (instancetype)colorWithRed:(CGFloat)r green:(CGFloat)g blue:(CGFloat)b alpha:(CGFloat)a;
+ (instancetype)colorWithRed:(CGFloat)r green:(CGFloat)g blue:(CGFloat)b;
- (instancetype)initWithCGColor:(CGColorRef)c NS_DESIGNATED_INITIALIZER;
@property (readonly) CGFloat red;
@property (readonly) CGFloat green;
@property (readonly) CGFloat blue;
@property (readonly) CGFloat alpha;
@property (class, strong, readonly) CIColor *blackColor API_AVAILABLE(ios(10.0));
@property (class, strong, readonly) CIColor *whiteColor API_AVAILABLE(ios(10.0));
@property (class, strong, readonly) CIColor *clearColor API_AVAILABLE(ios(10.0));
@end
NS_ASSUME_NONNULL_END
