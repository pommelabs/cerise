/* cerise: ASAuthorization, the controller that runs authorization requests,
   and the Sign in with Apple provider, request, credential and button.
   Written from Apple's public AuthenticationServices documentation
   (developer.apple.com/documentation/authenticationservices). */
#import <Foundation/Foundation.h>
#import <AuthenticationServices/ASFoundation.h>
NS_ASSUME_NONNULL_BEGIN

typedef NSString *ASAuthorizationScope NS_TYPED_EXTENSIBLE_ENUM;
AS_EXTERN ASAuthorizationScope const ASAuthorizationScopeFullName API_AVAILABLE(ios(13.0));
AS_EXTERN ASAuthorizationScope const ASAuthorizationScopeEmail API_AVAILABLE(ios(13.0));

typedef NSString *ASAuthorizationOpenIDOperation NS_TYPED_EXTENSIBLE_ENUM;
AS_EXTERN ASAuthorizationOpenIDOperation const ASAuthorizationOperationImplicit API_AVAILABLE(ios(13.0));
AS_EXTERN ASAuthorizationOpenIDOperation const ASAuthorizationOperationLogin API_AVAILABLE(ios(13.0));
AS_EXTERN ASAuthorizationOpenIDOperation const ASAuthorizationOperationRefresh API_AVAILABLE(ios(13.0));
AS_EXTERN ASAuthorizationOpenIDOperation const ASAuthorizationOperationLogout API_AVAILABLE(ios(13.0));

AS_EXTERN NSErrorDomain const ASAuthorizationErrorDomain API_AVAILABLE(ios(13.0));
typedef NS_ERROR_ENUM(ASAuthorizationErrorDomain, ASAuthorizationError) {
    ASAuthorizationErrorUnknown = 1000,
    ASAuthorizationErrorCanceled = 1001,
    ASAuthorizationErrorInvalidResponse = 1002,
    ASAuthorizationErrorNotHandled = 1003,
    ASAuthorizationErrorFailed = 1004,
    ASAuthorizationErrorNotInteractive API_AVAILABLE(ios(15.0)) = 1005,
    ASAuthorizationErrorMatchedExcludedCredential API_AVAILABLE(ios(18.0)) = 1006,
    ASAuthorizationErrorCredentialImport API_AVAILABLE(ios(18.2)) = 1007,
    ASAuthorizationErrorCredentialExport API_AVAILABLE(ios(18.2)) = 1008,
} API_AVAILABLE(ios(13.0));

API_AVAILABLE(ios(13.0))
@protocol ASAuthorizationProvider <NSObject>
@end

API_AVAILABLE(ios(13.0))
@protocol ASAuthorizationCredential <NSObject, NSCopying, NSSecureCoding>
@end

API_AVAILABLE(ios(13.0))
@interface ASAuthorization : NSObject
@property (nonatomic, readonly, strong) id<ASAuthorizationProvider> provider;
@property (nonatomic, readonly, strong) id<ASAuthorizationCredential> credential;
+ (instancetype)new NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
@end

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationRequest : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, strong) id<ASAuthorizationProvider> provider;
+ (instancetype)new NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
@end

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationOpenIDRequest : ASAuthorizationRequest
@property (nonatomic, copy, nullable) NSArray<ASAuthorizationScope> *requestedScopes;
@property (nonatomic, copy, nullable) NSString *state;
@property (nonatomic, copy, nullable) NSString *nonce;
@property (nonatomic, copy) ASAuthorizationOpenIDOperation requestedOperation;
@end

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationAppleIDRequest : ASAuthorizationOpenIDRequest
@property (nonatomic, copy, nullable) NSString *user;
@end

typedef NS_ENUM(NSInteger, ASAuthorizationAppleIDProviderCredentialState) {
    ASAuthorizationAppleIDProviderCredentialRevoked,
    ASAuthorizationAppleIDProviderCredentialAuthorized,
    ASAuthorizationAppleIDProviderCredentialNotFound,
    ASAuthorizationAppleIDProviderCredentialTransferred,
} API_AVAILABLE(ios(13.0));

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationAppleIDProvider : NSObject <ASAuthorizationProvider>
- (ASAuthorizationAppleIDRequest *)createRequest;
- (void)getCredentialStateForUserID:(NSString *)userID
                         completion:(void (^)(ASAuthorizationAppleIDProviderCredentialState credentialState, NSError *_Nullable error))completion;
@end
AS_EXTERN NSNotificationName const ASAuthorizationAppleIDProviderCredentialRevokedNotification API_AVAILABLE(ios(13.0));

typedef NS_ENUM(NSInteger, ASUserDetectionStatus) {
    ASUserDetectionStatusUnsupported,
    ASUserDetectionStatusUnknown,
    ASUserDetectionStatusLikelyReal,
} API_AVAILABLE(ios(13.0));

typedef NS_ENUM(NSInteger, ASUserAgeRange) {
    ASUserAgeRangeUnknown,
    ASUserAgeRangeChild,
    ASUserAgeRangeNotChild,
} API_AVAILABLE(ios(16.0));

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationAppleIDCredential : NSObject <ASAuthorizationCredential>
@property (nonatomic, readonly, copy) NSString *user;
@property (nonatomic, readonly, copy, nullable) NSString *state;
@property (nonatomic, readonly, copy) NSArray<ASAuthorizationScope> *authorizedScopes;
@property (nonatomic, readonly, copy, nullable) NSData *authorizationCode;
@property (nonatomic, readonly, copy, nullable) NSData *identityToken;
@property (nonatomic, readonly, copy, nullable) NSString *email;
@property (nonatomic, readonly, copy, nullable) NSPersonNameComponents *fullName;
@property (nonatomic, readonly) ASUserDetectionStatus realUserStatus;
@property (nonatomic, readonly) ASUserAgeRange userAgeRange API_AVAILABLE(ios(16.0));
+ (instancetype)new NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
@end

API_AVAILABLE(ios(12.0))
@interface ASPasswordCredential : NSObject <ASAuthorizationCredential>
- (instancetype)initWithUser:(NSString *)user password:(NSString *)password;
+ (instancetype)credentialWithUser:(NSString *)user password:(NSString *)password;
@property (nonatomic, readonly, copy) NSString *user;
@property (nonatomic, readonly, copy) NSString *password;
@end

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationPasswordRequest : ASAuthorizationRequest
@end

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationPasswordProvider : NSObject <ASAuthorizationProvider>
- (ASAuthorizationPasswordRequest *)createRequest;
@end

@class ASAuthorizationController;

API_AVAILABLE(ios(13.0))
@protocol ASAuthorizationControllerDelegate <NSObject>
@optional
- (void)authorizationController:(ASAuthorizationController *)controller didCompleteWithAuthorization:(ASAuthorization *)authorization;
- (void)authorizationController:(ASAuthorizationController *)controller didCompleteWithError:(NSError *)error;
@end

API_AVAILABLE(ios(13.0))
@protocol ASAuthorizationControllerPresentationContextProviding <NSObject>
- (ASPresentationAnchor)presentationAnchorForAuthorizationController:(ASAuthorizationController *)controller;
@end

typedef NS_OPTIONS(NSUInteger, ASAuthorizationControllerRequestOptions) {
    ASAuthorizationControllerRequestOptionPreferImmediatelyAvailableCredentials = 1 << 0,
} API_AVAILABLE(ios(16.0));

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationController : NSObject
@property (nonatomic, readonly, strong) NSArray<ASAuthorizationRequest *> *authorizationRequests;
@property (nonatomic, weak, nullable) id<ASAuthorizationControllerDelegate> delegate;
@property (nonatomic, weak, nullable) id<ASAuthorizationControllerPresentationContextProviding> presentationContextProvider;
- (instancetype)initWithAuthorizationRequests:(NSArray<ASAuthorizationRequest *> *)authorizationRequests NS_DESIGNATED_INITIALIZER;
- (void)performRequests;
- (void)performRequestsWithOptions:(ASAuthorizationControllerRequestOptions)options API_AVAILABLE(ios(16.0));
- (void)performAutoFillAssistedRequests API_AVAILABLE(ios(16.0));
- (void)cancel API_AVAILABLE(ios(16.0));
+ (instancetype)new NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
@end

typedef NS_ENUM(NSInteger, ASAuthorizationAppleIDButtonType) {
    ASAuthorizationAppleIDButtonTypeSignIn,
    ASAuthorizationAppleIDButtonTypeContinue,
    ASAuthorizationAppleIDButtonTypeSignUp API_AVAILABLE(ios(13.2)),
    ASAuthorizationAppleIDButtonTypeDefault = ASAuthorizationAppleIDButtonTypeSignIn,
} API_AVAILABLE(ios(13.0));

typedef NS_ENUM(NSInteger, ASAuthorizationAppleIDButtonStyle) {
    ASAuthorizationAppleIDButtonStyleWhite,
    ASAuthorizationAppleIDButtonStyleWhiteOutline,
    ASAuthorizationAppleIDButtonStyleBlack,
} API_AVAILABLE(ios(13.0));

API_AVAILABLE(ios(13.0))
@interface ASAuthorizationAppleIDButton : UIControl
+ (instancetype)buttonWithType:(ASAuthorizationAppleIDButtonType)type style:(ASAuthorizationAppleIDButtonStyle)style;
- (instancetype)initWithAuthorizationButtonType:(ASAuthorizationAppleIDButtonType)type authorizationButtonStyle:(ASAuthorizationAppleIDButtonStyle)style NS_DESIGNATED_INITIALIZER;
@property (nonatomic) CGFloat cornerRadius;
@end
NS_ASSUME_NONNULL_END
