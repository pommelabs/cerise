/* cerise: BGTaskScheduler, which registers launch handlers and submits
   background task requests. */
#import <Foundation/Foundation.h>
#import <BackgroundTasks/BGDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class BGTask, BGTaskRequest;
BG_EXTERN NSErrorDomain const BGTaskSchedulerErrorDomain API_AVAILABLE(ios(13.0));
typedef NS_ERROR_ENUM(BGTaskSchedulerErrorDomain, BGTaskSchedulerErrorCode) {
    BGTaskSchedulerErrorCodeUnavailable = 1,
    BGTaskSchedulerErrorCodeTooManyPendingTaskRequests = 2,
    BGTaskSchedulerErrorCodeNotPermitted = 3,
    BGTaskSchedulerErrorCodeImmediateRunIneligible API_AVAILABLE(ios(26.0)) = 4,
} API_AVAILABLE(ios(13.0));
API_AVAILABLE(ios(13.0))
@interface BGTaskScheduler : NSObject
@property (class, readonly, strong) BGTaskScheduler *sharedScheduler NS_SWIFT_NAME(shared);
- (BOOL)registerForTaskWithIdentifier:(NSString *)identifier usingQueue:(nullable dispatch_queue_t)queue launchHandler:(void (^)(__kindof BGTask *task))launchHandler NS_SWIFT_NAME(register(forTaskWithIdentifier:using:launchHandler:));
- (BOOL)submitTaskRequest:(BGTaskRequest *)taskRequest error:(NSError **)error NS_SWIFT_NAME(submit(_:));
- (void)cancelTaskRequestWithIdentifier:(NSString *)identifier NS_SWIFT_NAME(cancel(taskRequestWithIdentifier:));
- (void)cancelAllTaskRequests;
- (void)getPendingTaskRequestsWithCompletionHandler:(void (^)(NSArray<BGTaskRequest *> *taskRequests))completionHandler;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
