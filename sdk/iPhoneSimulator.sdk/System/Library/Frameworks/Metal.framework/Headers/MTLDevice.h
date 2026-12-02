/* cerise: MTLDevice. A subset: the protocol and the system default device. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(8.0))
@protocol MTLDevice <NSObject>
@property (nonnull, readonly) NSString *name;
@property (readonly) uint64_t registryID;
@property (readonly) uint64_t recommendedMaxWorkingSetSize;
@property (readonly) BOOL hasUnifiedMemory;
@end
MTL_EXTERN id<MTLDevice> __nullable MTLCreateSystemDefaultDevice(void) API_AVAILABLE(ios(8.0)) NS_RETURNS_RETAINED;
NS_ASSUME_NONNULL_END
