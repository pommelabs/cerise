/* cerise: AVAudioRecorder, which records audio into a file, and its
 * delegate.
 *
 * Written from Apple's public AVFAudio documentation
 * (developer.apple.com/documentation/avfaudio/avaudiorecorder).
 */
#import <AVFAudio/AVAudioTypes.h>
NS_ASSUME_NONNULL_BEGIN
@protocol AVAudioRecorderDelegate;
@class AVAudioFormat;
API_AVAILABLE(ios(3.0))
@interface AVAudioRecorder : NSObject
- (nullable instancetype)initWithURL:(NSURL *)url settings:(NSDictionary<NSString *, id> *)settings error:(NSError **)outError;
- (nullable instancetype)initWithURL:(NSURL *)url format:(AVAudioFormat *)format error:(NSError **)outError API_AVAILABLE(ios(10.0));
- (BOOL)prepareToRecord;
- (BOOL)record;
- (BOOL)recordAtTime:(NSTimeInterval)time API_AVAILABLE(ios(6.0));
- (BOOL)recordForDuration:(NSTimeInterval)duration;
- (BOOL)recordAtTime:(NSTimeInterval)time forDuration:(NSTimeInterval)duration API_AVAILABLE(ios(6.0));
- (void)pause;
- (void)stop;
- (BOOL)deleteRecording;
@property (nonatomic, readonly, getter=isRecording) BOOL recording;
@property (nonatomic, readonly) NSURL *url;
@property (nonatomic, readonly) NSDictionary<NSString *, id> *settings;
@property (nonatomic, readonly) AVAudioFormat *format API_AVAILABLE(ios(10.0));
@property (nonatomic, weak, nullable) id<AVAudioRecorderDelegate> delegate;
@property (nonatomic, readonly) NSTimeInterval currentTime;
@property (nonatomic, readonly) NSTimeInterval deviceCurrentTime API_AVAILABLE(ios(6.0));
@property (nonatomic, getter=isMeteringEnabled) BOOL meteringEnabled;
- (void)updateMeters;
- (float)peakPowerForChannel:(NSUInteger)channelNumber;
- (float)averagePowerForChannel:(NSUInteger)channelNumber;
@end
@protocol AVAudioRecorderDelegate <NSObject>
@optional
- (void)audioRecorderDidFinishRecording:(AVAudioRecorder *)recorder successfully:(BOOL)flag;
- (void)audioRecorderEncodeErrorDidOccur:(AVAudioRecorder *)recorder error:(NSError * _Nullable)error;
- (void)audioRecorderBeginInterruption:(AVAudioRecorder *)recorder API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(2.2, 8.0));
- (void)audioRecorderEndInterruption:(AVAudioRecorder *)recorder withOptions:(NSUInteger)flags API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(6.0, 8.0));
- (void)audioRecorderEndInterruption:(AVAudioRecorder *)recorder withFlags:(NSUInteger)flags API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(4.0, 6.0));
- (void)audioRecorderEndInterruption:(AVAudioRecorder *)recorder API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(2.2, 6.0));
@end
NS_ASSUME_NONNULL_END
