/* cerise: DCDevice, which makes a token identifying this device to the
   developer's server. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(11.0))
@interface DCDevice : NSObject
@property (class, readonly) DCDevice *currentDevice;
@property (getter=isSupported, readonly) BOOL supported;
- (void)generateTokenWithCompletionHandler:(void (^)(NSData *_Nullable token, NSError *_Nullable error))completion;
@end
NS_ASSUME_NONNULL_END
