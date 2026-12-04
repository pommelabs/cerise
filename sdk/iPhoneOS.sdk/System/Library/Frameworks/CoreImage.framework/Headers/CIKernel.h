/* cerise: CIKernel and CIColorKernel, custom image-processing routines
   loaded from a compiled Metal library. Written from
   developer.apple.com/documentation/coreimage/cikernel. */
#import <CoreImage/CoreImageDefines.h>
#import <CoreImage/CIImage.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(8.0))
@interface CIKernel : NSObject
+ (nullable instancetype)kernelWithFunctionName:(NSString *)name fromMetalLibraryData:(NSData *)data error:(NSError **)error API_AVAILABLE(ios(11.0));
@property (readonly, copy) NSString *name;
- (nullable CIImage *)applyWithExtent:(CGRect)extent roiCallback:(CGRect (^)(int index, CGRect destRect))callback arguments:(NSArray<id> *)args;
@end
API_AVAILABLE(ios(8.0))
@interface CIColorKernel : CIKernel
- (nullable CIImage *)applyWithExtent:(CGRect)extent arguments:(NSArray<id> *)args;
@end
NS_ASSUME_NONNULL_END
