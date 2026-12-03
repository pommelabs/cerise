/* cerise: PKContact, the billing or shipping contact Apple Pay returns. */
#import <Foundation/Foundation.h>
#import <Contacts/Contacts.h>
#import <PassKit/PKConstants.h>
NS_ASSUME_NONNULL_BEGIN
PK_EXTERN API_AVAILABLE(ios(9.0))
@interface PKContact : NSObject
@property (nonatomic, strong, nullable) NSPersonNameComponents *name;
@property (nonatomic, strong, nullable) CNPostalAddress *postalAddress;
@property (nonatomic, strong, nullable) NSString *emailAddress;
@property (nonatomic, strong, nullable) CNPhoneNumber *phoneNumber;
@end
NS_ASSUME_NONNULL_END
