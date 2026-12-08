/* cerise: ACAccountType. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_DEPRECATED("Use appropriate non-Apple SDK corresponding to the type of account you want to reference instead", ios(5.0, 15.0))
API_AVAILABLE(ios(6.0))
@interface ACAccountType : NSObject
@property (readonly, nonatomic) NSString *accountTypeDescription;
@property (readonly, nonatomic) NSString *identifier;
@property (readonly, nonatomic) BOOL accessGranted;
@end
NS_ASSUME_NONNULL_END
