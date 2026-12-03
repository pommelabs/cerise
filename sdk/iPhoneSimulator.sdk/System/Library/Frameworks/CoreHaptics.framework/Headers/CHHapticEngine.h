/* cerise: CHHapticEngine and pattern players. */
#import <CoreHaptics/CHHapticPattern.h>
NS_ASSUME_NONNULL_BEGIN
@protocol CHHapticDeviceCapability
@property (readonly) BOOL supportsHaptics;
@property (readonly) BOOL supportsAudio;
@end
@protocol CHHapticPatternPlayer <NSObject>
- (BOOL)startAtTime:(NSTimeInterval)time error:(NSError **)outError;
- (BOOL)stopAtTime:(NSTimeInterval)time error:(NSError **)outError;
- (BOOL)sendParameters:(NSArray<CHHapticDynamicParameter *> *)parameters atTime:(NSTimeInterval)time error:(NSError **)outError;
- (BOOL)cancelAndReturnError:(NSError **)outError;
@property (readwrite) BOOL isMuted;
@end
typedef NS_ENUM(NSInteger, CHHapticEngineStoppedReason) {
    CHHapticEngineStoppedReasonAudioSessionInterrupt = 1,
    CHHapticEngineStoppedReasonApplicationSuspended = 2,
    CHHapticEngineStoppedReasonIdleTimeout = 3,
    CHHapticEngineStoppedReasonNotifyWhenFinished = 4,
    CHHapticEngineStoppedReasonEngineDestroyed = 5,
    CHHapticEngineStoppedReasonGameControllerDisconnect = 6,
    CHHapticEngineStoppedReasonSystemError = -1,
};
typedef void (^CHHapticEngineStoppedHandler)(CHHapticEngineStoppedReason stoppedReason);
typedef void (^CHHapticEngineResetHandler)(void);
API_AVAILABLE(ios(13.0))
@interface CHHapticEngine : NSObject
+ (id<CHHapticDeviceCapability>)capabilitiesForHardware;
@property (readonly) NSTimeInterval currentTime;
@property (readwrite, atomic) CHHapticEngineStoppedHandler stoppedHandler;
@property (readwrite, atomic) CHHapticEngineResetHandler resetHandler;
@property (readwrite) BOOL playsHapticsOnly;
@property (readwrite) BOOL isAutoShutdownEnabled;
- (nullable instancetype)initAndReturnError:(NSError **)error;
- (BOOL)startAndReturnError:(NSError **)outError;
- (void)startWithCompletionHandler:(void (^_Nullable)(NSError *_Nullable error))completionHandler;
- (void)stopWithCompletionHandler:(void (^_Nullable)(NSError *_Nullable error))completionHandler;
- (nullable id<CHHapticPatternPlayer>)createPlayerWithPattern:(CHHapticPattern *)pattern error:(NSError **)outError;
@end
NS_ASSUME_NONNULL_END
