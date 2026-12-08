/* cerise: MXMetaData, the device and app details attached to a payload. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface MXMetaData : NSObject <NSSecureCoding>
@property (readonly, strong, nonatomic) NSString *regionFormat;
@property (readonly, strong, nonatomic) NSString *osVersion;
@property (readonly, strong, nonatomic) NSString *deviceType;
@property (readonly, strong, nonatomic) NSString *applicationBuildVersion;
@property (readonly, strong, nonatomic) NSString *platformArchitecture API_AVAILABLE(ios(14.0));
@property (readonly, nonatomic) pid_t pid API_AVAILABLE(ios(17.0));
@property (readonly, nonatomic) BOOL lowPowerModeEnabled API_AVAILABLE(ios(17.0));
@property (readonly, nonatomic) BOOL isTestFlightApp API_AVAILABLE(ios(17.0));
@property (readonly, nonatomic) NSString *bundleIdentifier API_AVAILABLE(ios(26.0));
- (NSData *)JSONRepresentation;
- (NSDictionary *)dictionaryRepresentation;
@end
NS_ASSUME_NONNULL_END
