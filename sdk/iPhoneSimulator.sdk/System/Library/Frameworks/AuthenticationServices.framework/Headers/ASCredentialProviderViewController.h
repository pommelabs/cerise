/* cerise: ASCredentialProviderViewController, the view controller an
   AutoFill credential provider extension subclasses. */
#import <AuthenticationServices/ASCredentialProviderExtensionContext.h>
#import <AuthenticationServices/ASPasswordCredentialIdentity.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(12.0))
@interface ASCredentialProviderViewController : UIViewController
@property (nonatomic, readonly, strong) ASCredentialProviderExtensionContext *extensionContext;
- (void)prepareCredentialListForServiceIdentifiers:(NSArray<ASCredentialServiceIdentifier *> *)serviceIdentifiers NS_SWIFT_NAME(prepareCredentialList(for:));
- (void)provideCredentialWithoutUserInteractionForIdentity:(ASPasswordCredentialIdentity *)credentialIdentity NS_SWIFT_NAME(provideCredentialWithoutUserInteraction(for:)) API_DEPRECATED_WITH_REPLACEMENT("provideCredentialWithoutUserInteractionForRequest:", ios(12.0, 17.0));
- (void)prepareInterfaceToProvideCredentialForIdentity:(ASPasswordCredentialIdentity *)credentialIdentity NS_SWIFT_NAME(prepareInterfaceToProvideCredential(for:)) API_DEPRECATED_WITH_REPLACEMENT("prepareInterfaceToProvideCredentialForRequest:", ios(12.0, 17.0));
- (void)prepareInterfaceForExtensionConfiguration;
@end
NS_ASSUME_NONNULL_END
