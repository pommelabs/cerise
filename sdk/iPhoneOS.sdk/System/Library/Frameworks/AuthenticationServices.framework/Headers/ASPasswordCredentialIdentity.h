/* cerise: ASPasswordCredentialIdentity, a saved password's user name and
   service, without the password. */
#import <AuthenticationServices/ASCredentialIdentity.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(12.0))
@interface ASPasswordCredentialIdentity : NSObject <NSCopying, NSSecureCoding, ASCredentialIdentity>
- (instancetype)initWithServiceIdentifier:(ASCredentialServiceIdentifier *)serviceIdentifier user:(NSString *)user recordIdentifier:(nullable NSString *)recordIdentifier NS_DESIGNATED_INITIALIZER;
+ (instancetype)identityWithServiceIdentifier:(ASCredentialServiceIdentifier *)serviceIdentifier user:(NSString *)user recordIdentifier:(nullable NSString *)recordIdentifier;
- (instancetype)init NS_UNAVAILABLE;
@property (nonatomic, readonly, strong) ASCredentialServiceIdentifier *serviceIdentifier;
@property (nonatomic, readonly, copy) NSString *user;
@property (nonatomic, readonly, copy, nullable) NSString *recordIdentifier;
@property (nonatomic) NSInteger rank;
@end
NS_ASSUME_NONNULL_END
