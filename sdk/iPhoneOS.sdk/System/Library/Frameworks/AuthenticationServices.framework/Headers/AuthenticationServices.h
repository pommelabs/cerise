/* cerise: AuthenticationServices umbrella. A subset: the web
   authentication session OAuth sign-ins use, Sign in with Apple (the
   authorization controller, the Apple ID provider and its credential), and
   AutoFill password credential providers. */
#import <AuthenticationServices/ASFoundation.h>
#import <AuthenticationServices/ASWebAuthenticationSession.h>
#import <AuthenticationServices/ASAuthorization.h>
#import <AuthenticationServices/ASExtensionErrors.h>
#import <AuthenticationServices/ASCredentialServiceIdentifier.h>
#import <AuthenticationServices/ASCredentialIdentity.h>
#import <AuthenticationServices/ASPasswordCredentialIdentity.h>
#import <AuthenticationServices/ASCredentialIdentityStore.h>
#import <AuthenticationServices/ASCredentialProviderExtensionContext.h>
#import <AuthenticationServices/ASCredentialProviderViewController.h>
