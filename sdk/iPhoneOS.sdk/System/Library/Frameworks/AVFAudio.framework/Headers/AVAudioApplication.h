/* cerise: AVAudioApplication (iOS 17), app-wide audio settings such as
   record permission and input muting. */
#import <AVFAudio/AVAudioSession.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, AVAudioApplicationRecordPermission) {
    AVAudioApplicationRecordPermissionUndetermined = 'undt',
    AVAudioApplicationRecordPermissionDenied = 'deny',
    AVAudioApplicationRecordPermissionGranted = 'grnt',
} API_AVAILABLE(ios(17.0));
API_AVAILABLE(ios(17.0))
@interface AVAudioApplication : NSObject
@property (class, readonly) AVAudioApplication *sharedInstance;
@property (readonly) AVAudioApplicationRecordPermission recordPermission;
+ (void)requestRecordPermissionWithCompletionHandler:(void (^)(BOOL granted))response;
@property (readonly, getter=isInputMuted) BOOL inputMuted;
- (BOOL)setInputMuted:(BOOL)muted error:(NSError **)outError;
@end
NS_ASSUME_NONNULL_END
