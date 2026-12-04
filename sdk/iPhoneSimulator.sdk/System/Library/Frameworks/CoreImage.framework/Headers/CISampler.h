/* cerise: CISampler, which reads pixels from an image for a custom
   kernel. Written from
   developer.apple.com/documentation/coreimage/cisampler. */
#import <CoreImage/CoreImageDefines.h>
#import <CoreImage/CIImage.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(9.0))
@interface CISampler : NSObject <NSCopying>
+ (instancetype)samplerWithImage:(CIImage *)im;
+ (instancetype)samplerWithImage:(CIImage *)im options:(nullable NSDictionary *)dict;
- (instancetype)initWithImage:(CIImage *)im;
- (instancetype)initWithImage:(CIImage *)im options:(nullable NSDictionary *)dict NS_DESIGNATED_INITIALIZER;
@property (readonly) CGRect extent;
@end
NS_ASSUME_NONNULL_END
