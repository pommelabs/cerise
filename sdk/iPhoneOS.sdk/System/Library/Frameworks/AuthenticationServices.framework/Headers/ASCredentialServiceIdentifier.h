/* cerise: ASCredentialServiceIdentifier, the website or app a credential
   is for. */
#import <AuthenticationServices/ASFoundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, ASCredentialServiceIdentifierType) {
  ASCredentialServiceIdentifierTypeDomain,
  ASCredentialServiceIdentifierTypeURL,
} NS_SWIFT_NAME(ASCredentialServiceIdentifier.IdentifierType) API_AVAILABLE(ios(12.0));
API_AVAILABLE(ios(12.0)) NS_SWIFT_SENDABLE
@interface ASCredentialServiceIdentifier : NSObject <NSCopying, NSSecureCoding>
- (instancetype)initWithIdentifier:(NSString *)identifier type:(ASCredentialServiceIdentifierType)type;
@property (nonatomic, readonly, copy) NSString *identifier;
@property (nonatomic, readonly) ASCredentialServiceIdentifierType type;
@end
NS_ASSUME_NONNULL_END
