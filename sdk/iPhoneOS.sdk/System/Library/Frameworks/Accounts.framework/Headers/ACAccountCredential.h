/* cerise: ACAccountCredential. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_DEPRECATED("Use appropriate non-Apple SDK corresponding to the type of account you want to reference instead", ios(5.0, 15.0))
API_AVAILABLE(ios(6.0))
@interface ACAccountCredential : NSObject <NSSecureCoding>
- (instancetype)initWithOAuthToken:(NSString *)token tokenSecret:(NSString *)secret;
- (instancetype)initWithOAuth2Token:(NSString *)token refreshToken:(nullable NSString *)refreshToken expiryDate:(nullable NSDate *)expiryDate;
@property (copy, nonatomic, nullable) NSString *oauthToken;
@end
NS_ASSUME_NONNULL_END
