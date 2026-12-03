/* cerise: PHPhotoLibrary, the user's shared photo library. */
#import <Foundation/Foundation.h>
#import <Photos/PhotosTypes.h>
NS_ASSUME_NONNULL_BEGIN

API_AVAILABLE(ios(8))
@interface PHPhotoLibrary : NSObject
+ (PHPhotoLibrary *)sharedPhotoLibrary;
+ (PHAuthorizationStatus)authorizationStatus;
+ (PHAuthorizationStatus)authorizationStatusForAccessLevel:(PHAccessLevel)accessLevel API_AVAILABLE(ios(14));
+ (void)requestAuthorization:(void (^)(PHAuthorizationStatus status))handler;
+ (void)requestAuthorizationForAccessLevel:(PHAccessLevel)accessLevel handler:(void (^)(PHAuthorizationStatus status))handler API_AVAILABLE(ios(14));
- (void)performChanges:(dispatch_block_t)changeBlock completionHandler:(nullable void (^)(BOOL success, NSError *_Nullable error))completionHandler;
@end

NS_ASSUME_NONNULL_END
