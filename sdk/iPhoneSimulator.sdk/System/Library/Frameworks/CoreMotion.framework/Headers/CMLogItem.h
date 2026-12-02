/* cerise: CMLogItem, the base of every motion sample. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(4.0))
@interface CMLogItem : NSObject <NSSecureCoding, NSCopying>
/* Seconds since the device booted when the sample was taken. */
@property (readonly, nonatomic) NSTimeInterval timestamp;
@end
NS_ASSUME_NONNULL_END
