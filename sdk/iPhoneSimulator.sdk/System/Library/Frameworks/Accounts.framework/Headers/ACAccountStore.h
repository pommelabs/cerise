/* cerise: ACAccountStore. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
@class ACAccount, ACAccountType, ACAccountCredential;
typedef NS_ENUM(NSInteger, ACAccountCredentialRenewResult) {
    ACAccountCredentialRenewResultRenewed,
    ACAccountCredentialRenewResultRejected,
    ACAccountCredentialRenewResultFailed,
};
typedef void (^ACAccountStoreSaveCompletionHandler)(BOOL success, NSError * _Nullable error);
typedef void (^ACAccountStoreRemoveCompletionHandler)(BOOL success, NSError * _Nullable error);
typedef void (^ACAccountStoreRequestAccessCompletionHandler)(BOOL granted, NSError * _Nullable error);
typedef void (^ACAccountStoreCredentialRenewalHandler)(ACAccountCredentialRenewResult renewResult, NSError * _Nullable error);
FOUNDATION_EXPORT NSString * const ACAccountStoreDidChangeNotification API_DEPRECATED("", ios(5.0, 15.0));
API_DEPRECATED("Use appropriate non-Apple SDK corresponding to the type of account you want to reference instead", ios(5.0, 15.0))
API_AVAILABLE(ios(6.0))
@interface ACAccountStore : NSObject
@property (readonly, weak, nonatomic) NSArray *accounts;
- (nullable ACAccount *)accountWithIdentifier:(NSString *)identifier;
- (nullable ACAccountType *)accountTypeWithAccountTypeIdentifier:(NSString *)typeIdentifier;
- (nullable NSArray *)accountsWithAccountType:(ACAccountType *)accountType;
- (void)saveAccount:(ACAccount *)account withCompletionHandler:(nullable ACAccountStoreSaveCompletionHandler)completionHandler;
- (void)requestAccessToAccountsWithType:(nullable ACAccountType *)accountType options:(nullable NSDictionary *)options completion:(ACAccountStoreRequestAccessCompletionHandler)completion;
- (void)renewCredentialsForAccount:(ACAccount *)account completion:(nullable ACAccountStoreCredentialRenewalHandler)completionHandler;
- (void)removeAccount:(ACAccount *)account withCompletionHandler:(nullable ACAccountStoreRemoveCompletionHandler)completionHandler;
@end
NS_ASSUME_NONNULL_END
