/* cerise: BGTask and its subclasses, the work the system launched the app
   to do. */
#import <Foundation/Foundation.h>
#import <BackgroundTasks/BGDefines.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface BGTask : NSObject
@property (copy, readonly) NSString *identifier;
@property (nullable, strong) void (^expirationHandler)(void);
- (void)setTaskCompletedWithSuccess:(BOOL)success NS_SWIFT_NAME(setTaskCompleted(success:));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(13.0))
@interface BGProcessingTask : BGTask
@end
API_AVAILABLE(ios(17.0))
@interface BGHealthResearchTask : BGProcessingTask
@end
API_AVAILABLE(ios(13.0))
@interface BGAppRefreshTask : BGTask
@end
API_AVAILABLE(ios(26.0))
@interface BGContinuedProcessingTask : BGTask
@property (copy, readonly) NSString *title;
@property (copy, readonly) NSString *subtitle;
- (void)updateTitle:(NSString *)title subtitle:(NSString *)subtitle;
@end
NS_ASSUME_NONNULL_END
