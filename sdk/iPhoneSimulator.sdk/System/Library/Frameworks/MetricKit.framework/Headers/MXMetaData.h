/* cerise: MXMetaData, the device and app details attached to a payload. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface MXMetaData : NSObject <NSSecureCoding>
@property (readonly, strong, nonatomic) NSString *regionFormat;
@property (readonly, strong, nonatomic) NSString *osVersion;
@property (readonly, strong, nonatomic) NSString *deviceType;
@property (readonly, strong, nonatomic) NSString *applicationBuildVersion;
@property (readonly, strong, nonatomic) NSString *platformArchitecture;
@property (readonly, nonatomic) pid_t pid;
@property (readonly, nonatomic) BOOL lowPowerModeEnabled;
@property (readonly, nonatomic) BOOL isTestFlightApp;
@property (readonly, nonatomic) NSString *bundleIdentifier;
- (NSData *)JSONRepresentation;
- (NSDictionary *)dictionaryRepresentation;
@end
NS_ASSUME_NONNULL_END
