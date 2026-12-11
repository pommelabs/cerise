/* cerise: MTLResource, the base of buffers and textures, and the storage
   options that place them. Values from Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLDevice;
@protocol MTLHeap;

typedef NS_ENUM(NSUInteger, MTLPurgeableState) {
    MTLPurgeableStateKeepCurrent = 1,
    MTLPurgeableStateNonVolatile = 2,
    MTLPurgeableStateVolatile = 3,
    MTLPurgeableStateEmpty = 4,
} API_AVAILABLE(ios(8.0));

typedef NS_ENUM(NSUInteger, MTLCPUCacheMode) {
    MTLCPUCacheModeDefaultCache = 0,
    MTLCPUCacheModeWriteCombined = 1,
} API_AVAILABLE(ios(8.0));

typedef NS_ENUM(NSUInteger, MTLStorageMode) {
    MTLStorageModeShared = 0,
    MTLStorageModeManaged API_UNAVAILABLE(ios) = 1,
    MTLStorageModePrivate = 2,
    MTLStorageModeMemoryless API_AVAILABLE(ios(10.0)) = 3,
} API_AVAILABLE(ios(9.0));

typedef NS_ENUM(NSUInteger, MTLHazardTrackingMode) {
    MTLHazardTrackingModeDefault = 0,
    MTLHazardTrackingModeUntracked = 1,
    MTLHazardTrackingModeTracked = 2,
} API_AVAILABLE(ios(13.0));

#define MTLResourceCPUCacheModeShift 0
#define MTLResourceCPUCacheModeMask (0xfUL << MTLResourceCPUCacheModeShift)
#define MTLResourceStorageModeShift 4
#define MTLResourceStorageModeMask (0xfUL << MTLResourceStorageModeShift)
#define MTLResourceHazardTrackingModeShift 8
#define MTLResourceHazardTrackingModeMask (0x3UL << MTLResourceHazardTrackingModeShift)

typedef NS_OPTIONS(NSUInteger, MTLResourceOptions) {
    MTLResourceCPUCacheModeDefaultCache NS_SWIFT_NAME(cpuCacheModeDefaultCache) = MTLCPUCacheModeDefaultCache << MTLResourceCPUCacheModeShift,
    MTLResourceCPUCacheModeWriteCombined = MTLCPUCacheModeWriteCombined << MTLResourceCPUCacheModeShift,
    MTLResourceStorageModeShared NS_SWIFT_NAME(storageModeShared) API_AVAILABLE(ios(9.0)) = MTLStorageModeShared << MTLResourceStorageModeShift,
    MTLResourceStorageModeManaged API_UNAVAILABLE(ios) = 1UL << MTLResourceStorageModeShift,
    MTLResourceStorageModePrivate API_AVAILABLE(ios(9.0)) = MTLStorageModePrivate << MTLResourceStorageModeShift,
    MTLResourceStorageModeMemoryless API_AVAILABLE(ios(10.0)) = 3UL << MTLResourceStorageModeShift,
    MTLResourceHazardTrackingModeDefault NS_SWIFT_NAME(hazardTrackingModeDefault) API_AVAILABLE(ios(13.0)) = 0UL << MTLResourceHazardTrackingModeShift,
    MTLResourceHazardTrackingModeUntracked API_AVAILABLE(ios(10.0)) = 1UL << MTLResourceHazardTrackingModeShift,
    MTLResourceHazardTrackingModeTracked API_AVAILABLE(ios(13.0)) = 2UL << MTLResourceHazardTrackingModeShift,
    MTLResourceOptionCPUCacheModeDefault = MTLResourceCPUCacheModeDefaultCache,
    MTLResourceOptionCPUCacheModeWriteCombined = MTLResourceCPUCacheModeWriteCombined,
} API_AVAILABLE(ios(8.0));

API_AVAILABLE(ios(16.0))
@protocol MTLAllocation <NSObject>
@property (readonly) NSUInteger allocatedSize;
@end

API_AVAILABLE(ios(8.0))
@protocol MTLResource <MTLAllocation>
@property (nullable, copy, atomic) NSString *label;
@property (readonly) id<MTLDevice> device;
@property (readonly) MTLCPUCacheMode cpuCacheMode;
@property (readonly) MTLStorageMode storageMode API_AVAILABLE(ios(9.0));
@property (readonly) MTLHazardTrackingMode hazardTrackingMode API_AVAILABLE(ios(13.0));
@property (readonly) MTLResourceOptions resourceOptions API_AVAILABLE(ios(13.0));
- (MTLPurgeableState)setPurgeableState:(MTLPurgeableState)state;
@property (readonly, nullable) id<MTLHeap> heap API_AVAILABLE(ios(10.0));
@property (readonly) NSUInteger heapOffset API_AVAILABLE(ios(13.0));
@property (readonly) NSUInteger allocatedSize API_AVAILABLE(ios(11.0));
- (void)makeAliasable API_AVAILABLE(ios(10.0));
- (BOOL)isAliasable API_AVAILABLE(ios(10.0));
@end
NS_ASSUME_NONNULL_END
