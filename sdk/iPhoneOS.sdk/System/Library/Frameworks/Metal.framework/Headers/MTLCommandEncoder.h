/* cerise: MTLCommandEncoder, the base of every encoder. From Apple's Metal
   documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLDevice;
typedef NS_OPTIONS(NSUInteger, MTLResourceUsage) {
    MTLResourceUsageRead = 1 << 0,
    MTLResourceUsageWrite = 1 << 1,
    MTLResourceUsageSample API_DEPRECATED("Use MTLResourceUsageRead", ios(11.0, 16.0)) = 1 << 2,
} API_AVAILABLE(ios(11.0));
typedef NS_OPTIONS(NSUInteger, MTLBarrierScope) {
    MTLBarrierScopeBuffers = 1 << 0,
    MTLBarrierScopeTextures = 1 << 1,
    MTLBarrierScopeRenderTargets API_AVAILABLE(ios(14.0)) = 1 << 2,
} API_AVAILABLE(ios(12.0));
typedef NS_OPTIONS(NSUInteger, MTLStages) {
    MTLStageVertex = 1 << 0,
    MTLStageFragment = 1 << 1,
    MTLStageTile = 1 << 2,
    MTLStageObject = 1 << 3,
    MTLStageMesh = 1 << 4,
    MTLStageResourceState = 1 << 26,
    MTLStageDispatch = 1 << 27,
    MTLStageBlit = 1 << 28,
    MTLStageAccelerationStructure = 1 << 29,
    MTLStageMachineLearning = 1 << 30,
    MTLStageAll = NSIntegerMax,
} API_AVAILABLE(ios(26.0));
API_AVAILABLE(ios(8.0))
@protocol MTLCommandEncoder <NSObject>
@property (readonly) id<MTLDevice> device;
@property (nullable, copy, atomic) NSString *label;
- (void)endEncoding;
- (void)insertDebugSignpost:(NSString *)string;
- (void)pushDebugGroup:(NSString *)string;
- (void)popDebugGroup;
@end
NS_ASSUME_NONNULL_END
