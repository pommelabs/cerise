/* cerise: ASCredentialIdentity, what AutoFill shows for a saved credential. */
#import <AuthenticationServices/ASCredentialServiceIdentifier.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(17.0))
@protocol ASCredentialIdentity <NSObject>
@property (nonatomic, readonly, strong) ASCredentialServiceIdentifier *serviceIdentifier;
@property (nonatomic, readonly, copy) NSString *user;
@property (nonatomic, readonly, copy, nullable) NSString *recordIdentifier;
@property (nonatomic) NSInteger rank;
@end
NS_ASSUME_NONNULL_END
