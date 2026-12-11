/* cerise: MTLLibrary and MTLFunction. From Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLDevice;
@class MTLFunctionConstantValues;
typedef NS_ENUM(NSUInteger, MTLFunctionType) {
    MTLFunctionTypeVertex = 1,
    MTLFunctionTypeFragment = 2,
    MTLFunctionTypeKernel = 3,
    MTLFunctionTypeVisible API_AVAILABLE(ios(14.0)) = 5,
    MTLFunctionTypeIntersection API_AVAILABLE(ios(14.0)) = 6,
    MTLFunctionTypeMesh API_AVAILABLE(ios(16.0)) = 7,
    MTLFunctionTypeObject API_AVAILABLE(ios(16.0)) = 8,
} API_AVAILABLE(ios(8.0));
typedef NS_ENUM(NSUInteger, MTLLanguageVersion) {
    MTLLanguageVersion1_0 API_DEPRECATED("Use a newer language standard", ios(9.0, 16.0)) = (1 << 16),
    MTLLanguageVersion1_1 = (1 << 16) + 1,
    MTLLanguageVersion1_2 = (1 << 16) + 2,
    MTLLanguageVersion2_0 = (2 << 16),
    MTLLanguageVersion2_1 = (2 << 16) + 1,
    MTLLanguageVersion2_2 = (2 << 16) + 2,
    MTLLanguageVersion2_3 = (2 << 16) + 3,
    MTLLanguageVersion2_4 = (2 << 16) + 4,
    MTLLanguageVersion3_0 = (3 << 16) + 0,
    MTLLanguageVersion3_1 = (3 << 16) + 1,
    MTLLanguageVersion3_2 = (3 << 16) + 2,
} API_AVAILABLE(ios(9.0));
typedef NS_ENUM(NSUInteger, MTLLibraryType) {
    MTLLibraryTypeExecutable = 0,
    MTLLibraryTypeDynamic = 1,
} API_AVAILABLE(ios(14.0));
MTL_EXTERN NSErrorDomain const MTLLibraryErrorDomain API_AVAILABLE(ios(8.0));
typedef NS_ENUM(NSUInteger, MTLLibraryError) {
    MTLLibraryErrorUnsupported = 1,
    MTLLibraryErrorInternal = 2,
    MTLLibraryErrorCompileFailure = 3,
    MTLLibraryErrorCompileWarning = 4,
    MTLLibraryErrorFunctionNotFound API_AVAILABLE(ios(10.0)) = 5,
    MTLLibraryErrorFileNotFound API_AVAILABLE(ios(10.0)) = 6,
} API_AVAILABLE(ios(8.0));

API_AVAILABLE(ios(8.0))
@protocol MTLFunction <NSObject>
@property (nullable, copy, atomic) NSString *label API_AVAILABLE(ios(10.0));
@property (readonly) id<MTLDevice> device;
@property (readonly) MTLFunctionType functionType;
@property (readonly) NSString *name;
@property (readonly) NSDictionary<NSString *, id> *functionConstantsDictionary API_AVAILABLE(ios(10.0));
@end

API_AVAILABLE(ios(8.0))
@protocol MTLLibrary <NSObject>
@property (nullable, copy, atomic) NSString *label;
@property (readonly) id<MTLDevice> device;
- (nullable id<MTLFunction>)newFunctionWithName:(NSString *)functionName NS_SWIFT_NAME(makeFunction(name:));
- (nullable id<MTLFunction>)newFunctionWithName:(NSString *)name constantValues:(MTLFunctionConstantValues *)constantValues error:(__autoreleasing NSError **)error API_AVAILABLE(ios(10.0)) NS_SWIFT_NAME(makeFunction(name:constantValues:));
- (void)newFunctionWithName:(NSString *)name constantValues:(MTLFunctionConstantValues *)constantValues completionHandler:(void (^)(id<MTLFunction> __nullable function, NSError * __nullable error))completionHandler API_AVAILABLE(ios(10.0)) NS_SWIFT_NAME(makeFunction(name:constantValues:completionHandler:));
@property (readonly) NSArray<NSString *> *functionNames;
@property (readonly) MTLLibraryType type API_AVAILABLE(ios(14.0));
@property (readonly, nullable) NSString *installName API_AVAILABLE(ios(14.0));
@end
NS_ASSUME_NONNULL_END
