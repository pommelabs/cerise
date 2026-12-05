/* cerise: ACAccount. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
@class ACAccountType, ACAccountCredential;
API_DEPRECATED("Use appropriate non-Apple SDK corresponding to the type of account you want to reference instead", ios(5.0, 15.0))
@interface ACAccount : NSObject <NSSecureCoding>
- (instancetype)initWithAccountType:(ACAccountType *)type;
@property (readonly, weak, nonatomic) NSString *identifier;
@property (strong, nonatomic) ACAccountType *accountType;
@property (copy, nonatomic) NSString *accountDescription;
@property (copy, nonatomic) NSString *username;
@property (readonly, nonatomic) NSString *userFullName;
@property (strong, nonatomic, nullable) ACAccountCredential *credential;
@end
NS_ASSUME_NONNULL_END
