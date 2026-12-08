/* cerise: NSPointerFunctions. */
#import <Foundation/NSObject.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_OPTIONS(NSUInteger, NSPointerFunctionsOptions) {
    NSPointerFunctionsStrongMemory = 0,
    NSPointerFunctionsOpaqueMemory = 2,
    NSPointerFunctionsMallocMemory = 3,
    NSPointerFunctionsMachVirtualMemory = 4,
    NSPointerFunctionsWeakMemory = 5,
    NSPointerFunctionsObjectPersonality = 0,
    NSPointerFunctionsOpaquePersonality = 0x100,
    NSPointerFunctionsObjectPointerPersonality = 0x200,
    NSPointerFunctionsCStringPersonality = 768,
    NSPointerFunctionsStructPersonality = 0x400,
    NSPointerFunctionsIntegerPersonality = 1280,
    NSPointerFunctionsCopyIn = 0x10000,
};
API_AVAILABLE(ios(6.0))
@interface NSPointerFunctions : NSObject <NSCopying>
- (instancetype)initWithOptions:(NSPointerFunctionsOptions)options NS_DESIGNATED_INITIALIZER;
+ (NSPointerFunctions *)pointerFunctionsWithOptions:(NSPointerFunctionsOptions)options;
@property (nullable) NSUInteger (*hashFunction)(const void *item, NSUInteger (* _Nullable size)(const void *item));
@property (nullable) BOOL (*isEqualFunction)(const void *item1, const void *item2, NSUInteger (* _Nullable size)(const void *item));
@property (nullable) NSUInteger (*sizeFunction)(const void *item);
@property (nullable) NSString * _Nullable (*descriptionFunction)(const void *item);
@property (nullable) void (*relinquishFunction)(const void *item, NSUInteger (* _Nullable size)(const void *item));
@property (nullable) void * _Nonnull (*acquireFunction)(const void *src, NSUInteger (* _Nullable size)(const void *item), BOOL shouldCopy);
@property BOOL usesStrongWriteBarrier;
@property BOOL usesWeakReadAndWriteBarriers;
@end
NS_ASSUME_NONNULL_END
