/* cerise: CIVector, a small vector of CGFloat values passed to filters. */
#import <CoreImage/CoreImageDefines.h>
NS_ASSUME_NONNULL_BEGIN
CORE_IMAGE_EXPORT API_AVAILABLE(ios(5.0))
@interface CIVector : NSObject <NSCopying, NSSecureCoding>
+ (instancetype)vectorWithValues:(const CGFloat *)values count:(size_t)count;
+ (instancetype)vectorWithX:(CGFloat)x;
+ (instancetype)vectorWithX:(CGFloat)x Y:(CGFloat)y;
+ (instancetype)vectorWithX:(CGFloat)x Y:(CGFloat)y Z:(CGFloat)z;
+ (instancetype)vectorWithX:(CGFloat)x Y:(CGFloat)y Z:(CGFloat)z W:(CGFloat)w;
+ (instancetype)vectorWithCGPoint:(CGPoint)p;
+ (instancetype)vectorWithCGRect:(CGRect)r;
- (instancetype)initWithX:(CGFloat)x Y:(CGFloat)y;
@property (readonly) size_t count;
- (CGFloat)valueAtIndex:(size_t)index;
@property (readonly) CGFloat X;
@property (readonly) CGFloat Y;
@property (readonly) CGFloat Z;
@property (readonly) CGFloat W;
@property (readonly) CGPoint CGPointValue;
@property (readonly) CGRect CGRectValue;
@end
NS_ASSUME_NONNULL_END
