/* cerise: NSURLCredential. */
#import <Foundation/NSObject.h>
@class NSString, NSArray<ObjectType>;
NS_ASSUME_NONNULL_BEGIN
typedef NSUInteger NSURLCredentialPersistence; /* enumerators await measurement */
@interface NSURLCredential : NSObject <NSSecureCoding, NSCopying>
@property (readonly) NSURLCredentialPersistence persistence;
- (instancetype)initWithUser:(NSString *)user password:(NSString *)password persistence:(NSURLCredentialPersistence)persistence;
+ (NSURLCredential *)credentialWithUser:(NSString *)user password:(NSString *)password persistence:(NSURLCredentialPersistence)persistence;
@property (nullable, readonly, copy) NSString *user;
@property (nullable, readonly, copy) NSString *password;
@property (readonly) BOOL hasPassword;
- (instancetype)initWithTrust:(void *)trust;
+ (NSURLCredential *)credentialForTrust:(void *)trust;
@end
NS_ASSUME_NONNULL_END
