/* cerise: UNNotification, a delivered local or remote notification. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface UNNotification : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, copy) NSDate *date;
- (instancetype)init NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
