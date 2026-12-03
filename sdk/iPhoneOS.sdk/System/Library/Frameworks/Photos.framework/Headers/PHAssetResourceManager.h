/* cerise: PHAssetResourceManager, which reads asset resources' data. */
#import <Foundation/Foundation.h>
#import <Photos/PHAssetResource.h>
NS_ASSUME_NONNULL_BEGIN

typedef int32_t PHAssetResourceDataRequestID;
typedef void (^PHAssetResourceProgressHandler)(double progress);

API_AVAILABLE(ios(9))
@interface PHAssetResourceRequestOptions : NSObject <NSCopying>
@property (nonatomic, assign, getter=isNetworkAccessAllowed) BOOL networkAccessAllowed;
@property (nonatomic, copy, nullable) PHAssetResourceProgressHandler progressHandler;
@end

API_AVAILABLE(ios(9))
@interface PHAssetResourceManager : NSObject
+ (PHAssetResourceManager *)defaultManager;
- (PHAssetResourceDataRequestID)requestDataForAssetResource:(PHAssetResource *)resource options:(nullable PHAssetResourceRequestOptions *)options dataReceivedHandler:(void (^)(NSData *data))handler completionHandler:(void (^)(NSError *_Nullable error))completionHandler;
- (void)writeDataForAssetResource:(PHAssetResource *)resource toFile:(NSURL *)fileURL options:(nullable PHAssetResourceRequestOptions *)options completionHandler:(void (^)(NSError *_Nullable error))completionHandler;
- (void)cancelDataRequest:(PHAssetResourceDataRequestID)requestID;
@end

NS_ASSUME_NONNULL_END
