/* cerise: DCAppAttestService, which creates keys that attest to the app's
   integrity. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(14.0))
@interface DCAppAttestService : NSObject
@property (class, readonly) DCAppAttestService *sharedService;
@property (getter=isSupported, readonly) BOOL supported;
- (void)generateKeyWithCompletionHandler:(void (^)(NSString *_Nullable keyId, NSError *_Nullable error))completionHandler;
- (void)attestKey:(NSString *)keyId clientDataHash:(NSData *)clientDataHash completionHandler:(void (^)(NSData *_Nullable attestationObject, NSError *_Nullable error))completionHandler;
- (void)generateAssertion:(NSString *)keyId clientDataHash:(NSData *)clientDataHash completionHandler:(void (^)(NSData *_Nullable assertionObject, NSError *_Nullable error))completionHandler;
@end
NS_ASSUME_NONNULL_END
