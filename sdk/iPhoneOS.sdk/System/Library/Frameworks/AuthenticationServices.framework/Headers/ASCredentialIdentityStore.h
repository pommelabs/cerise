/* cerise: ASCredentialIdentityStore, the identities an AutoFill provider
   offers the system. */
#import <AuthenticationServices/ASPasswordCredentialIdentity.h>
NS_ASSUME_NONNULL_BEGIN
AS_EXTERN NSErrorDomain const ASCredentialIdentityStoreErrorDomain API_AVAILABLE(ios(12.0));
typedef NS_ERROR_ENUM(ASCredentialIdentityStoreErrorDomain, ASCredentialIdentityStoreErrorCode) {
  ASCredentialIdentityStoreErrorCodeInternalError = 0,
  ASCredentialIdentityStoreErrorCodeStoreDisabled = 1,
  ASCredentialIdentityStoreErrorCodeStoreBusy = 2,
} API_AVAILABLE(ios(12.0));
API_AVAILABLE(ios(12.0))
@interface ASCredentialIdentityStoreState : NSObject
@property (nonatomic, readonly, getter=isEnabled) BOOL enabled;
@property (nonatomic, readonly) BOOL supportsIncrementalUpdates;
@end
API_AVAILABLE(ios(12.0))
@interface ASCredentialIdentityStore : NSObject
@property (class, nonatomic, readonly) ASCredentialIdentityStore *sharedStore NS_SWIFT_NAME(shared);
- (instancetype)init NS_UNAVAILABLE;
- (void)getCredentialIdentityStoreStateWithCompletion:(void (^)(ASCredentialIdentityStoreState *state))completion;
- (void)saveCredentialIdentities:(NSArray<ASPasswordCredentialIdentity *> *)credentialIdentities completion:(void (^ _Nullable)(BOOL success, NSError * _Nullable error))completion;
- (void)removeCredentialIdentities:(NSArray<ASPasswordCredentialIdentity *> *)credentialIdentities completion:(void (^ _Nullable)(BOOL success, NSError * _Nullable error))completion;
- (void)removeAllCredentialIdentitiesWithCompletion:(void (^ _Nullable)(BOOL success, NSError * _Nullable error))completion;
- (void)replaceCredentialIdentitiesWithIdentities:(NSArray<ASPasswordCredentialIdentity *> *)newCredentialIdentities completion:(void (^ _Nullable)(BOOL success, NSError * _Nullable error))completion;
@end
NS_ASSUME_NONNULL_END
