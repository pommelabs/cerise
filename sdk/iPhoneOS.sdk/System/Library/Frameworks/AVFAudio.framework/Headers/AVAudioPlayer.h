/* cerise: AVAudioPlayer, which plays audio from a file or from memory,
 * and its delegate.
 *
 * Written from Apple's public AVFAudio documentation
 * (developer.apple.com/documentation/avfaudio/avaudioplayer).
 */
#import <AVFAudio/AVAudioTypes.h>
NS_ASSUME_NONNULL_BEGIN
@protocol AVAudioPlayerDelegate;
@class AVAudioFormat;
@interface AVAudioPlayer : NSObject
- (nullable instancetype)initWithContentsOfURL:(NSURL *)url error:(NSError **)outError;
- (nullable instancetype)initWithData:(NSData *)data error:(NSError **)outError;
- (nullable instancetype)initWithContentsOfURL:(NSURL *)url fileTypeHint:(nullable NSString *)utiString error:(NSError **)outError API_AVAILABLE(ios(7.0));
- (nullable instancetype)initWithData:(NSData *)data fileTypeHint:(nullable NSString *)utiString error:(NSError **)outError API_AVAILABLE(ios(7.0));
- (BOOL)prepareToPlay;
- (BOOL)play;
- (BOOL)playAtTime:(NSTimeInterval)time API_AVAILABLE(ios(4.0));
- (void)pause;
- (void)stop;
@property (nonatomic, readonly, getter=isPlaying) BOOL playing;
@property (nonatomic, readonly) NSUInteger numberOfChannels;
@property (nonatomic, readonly) NSTimeInterval duration;
@property (nonatomic, weak, nullable) id<AVAudioPlayerDelegate> delegate;
@property (nonatomic, readonly, nullable) NSURL *url;
@property (nonatomic, readonly, nullable) NSData *data;
@property (nonatomic) float pan API_AVAILABLE(ios(4.0));
@property (nonatomic) float volume;
- (void)setVolume:(float)volume fadeDuration:(NSTimeInterval)duration API_AVAILABLE(ios(10.0));
@property (nonatomic) BOOL enableRate API_AVAILABLE(ios(5.0));
@property (nonatomic) float rate API_AVAILABLE(ios(5.0));
@property (nonatomic) NSTimeInterval currentTime;
@property (nonatomic, readonly) NSTimeInterval deviceCurrentTime API_AVAILABLE(ios(4.0));
@property (nonatomic) NSInteger numberOfLoops;
@property (nonatomic, readonly) NSDictionary<NSString *, id> *settings API_AVAILABLE(ios(4.0));
@property (nonatomic, readonly) AVAudioFormat *format API_AVAILABLE(ios(10.0));
@property (nonatomic, getter=isMeteringEnabled) BOOL meteringEnabled;
- (void)updateMeters;
- (float)peakPowerForChannel:(NSUInteger)channelNumber;
- (float)averagePowerForChannel:(NSUInteger)channelNumber;
@end
@protocol AVAudioPlayerDelegate <NSObject>
@optional
- (void)audioPlayerDidFinishPlaying:(AVAudioPlayer *)player successfully:(BOOL)flag;
- (void)audioPlayerDecodeErrorDidOccur:(AVAudioPlayer *)player error:(NSError * _Nullable)error;
- (void)audioPlayerBeginInterruption:(AVAudioPlayer *)player API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(2.2, 8.0));
- (void)audioPlayerEndInterruption:(AVAudioPlayer *)player withOptions:(NSUInteger)flags API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(6.0, 8.0));
- (void)audioPlayerEndInterruption:(AVAudioPlayer *)player withFlags:(NSUInteger)flags API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(4.0, 6.0));
- (void)audioPlayerEndInterruption:(AVAudioPlayer *)player API_DEPRECATED("Use AVAudioSessionInterruptionNotification.", ios(2.2, 6.0));
@end
NS_ASSUME_NONNULL_END
