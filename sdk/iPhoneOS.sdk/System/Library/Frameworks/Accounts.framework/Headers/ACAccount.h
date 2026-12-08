/* cerise: ACAccount. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
@class ACAccountType, ACAccountCredential;
API_DEPRECATED("Use appropriate non-Apple SDK corresponding to the type of account you want to reference instead", ios(5.0, 15.0))
API_AVAILABLE(ios(6.0))
@interface ACAccount : NSObject <NSSecureCoding>
- (instancetype)initWithAccountType:(ACAccountType *)type;
@property (readonly, weak, nonatomic) NSString *identifier;
@property (strong, nonatomic) ACAccountType *accountType;
@property (copy, nonatomic) NSString *accountDescription;
@property (copy, nonatomic) NSString *username;
@property (readonly, nonatomic) NSString *userFullName API_AVAILABLE(ios(7.0));
@property (strong, nonatomic, nullable) ACAccountCredential *credential;
@end
NS_ASSUME_NONNULL_END
