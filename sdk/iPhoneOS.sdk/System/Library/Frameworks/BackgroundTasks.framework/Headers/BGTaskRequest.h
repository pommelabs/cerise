/* cerise: BGTaskRequest and its subclasses, which ask the system to launch
   the app later for background work. */
#import <Foundation/Foundation.h>
#import <BackgroundTasks/BGDefines.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface BGTaskRequest : NSObject <NSCopying>
@property (readonly, copy) NSString *identifier;
@property (copy, nullable) NSDate *earliestBeginDate;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(13.0))
@interface BGAppRefreshTaskRequest : BGTaskRequest
- (instancetype)initWithIdentifier:(NSString *)identifier;
@end
API_AVAILABLE(ios(13.0))
@interface BGProcessingTaskRequest : BGTaskRequest
- (instancetype)initWithIdentifier:(NSString *)identifier;
@property (assign) BOOL requiresNetworkConnectivity;
@property (assign) BOOL requiresExternalPower;
@end
NS_ASSUME_NONNULL_END
