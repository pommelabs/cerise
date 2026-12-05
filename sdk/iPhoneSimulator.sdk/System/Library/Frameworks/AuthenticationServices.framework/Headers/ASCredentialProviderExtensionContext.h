/* cerise: ASCredentialProviderExtensionContext, how a credential provider
   extension hands back a credential or gives up. */
#import <AuthenticationServices/ASAuthorization.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(12.0))
@interface ASCredentialProviderExtensionContext : NSExtensionContext
- (void)completeRequestWithSelectedCredential:(ASPasswordCredential *)credential completionHandler:(void (^ _Nullable)(BOOL expired))completionHandler;
- (void)completeExtensionConfigurationRequest;
- (void)cancelRequestWithError:(NSError *)error;
@end
NS_ASSUME_NONNULL_END
