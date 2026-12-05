/* cerise: AVAudioBuffer and AVAudioPCMBuffer. Written from Apple's public
 * AVFAudio documentation. */
#import <AVFAudio/AVAudioFormat.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(8.0))
@interface AVAudioBuffer : NSObject <NSCopying, NSMutableCopying>
@property (nonatomic, readonly) AVAudioFormat *format;
@property (nonatomic, readonly) const AudioBufferList *audioBufferList;
@property (nonatomic, readonly) AudioBufferList *mutableAudioBufferList;
@end
API_AVAILABLE(ios(8.0))
@interface AVAudioPCMBuffer : AVAudioBuffer
- (nullable instancetype)initWithPCMFormat:(AVAudioFormat *)format frameCapacity:(AVAudioFrameCount)frameCapacity NS_DESIGNATED_INITIALIZER;
- (instancetype)init NS_UNAVAILABLE;
@property (nonatomic, readonly) AVAudioFrameCount frameCapacity;
@property (nonatomic) AVAudioFrameCount frameLength;
@property (nonatomic, readonly) NSUInteger stride;
@property (nonatomic, readonly) float * _Nonnull const * _Nullable floatChannelData NS_RETURNS_INNER_POINTER;
@property (nonatomic, readonly) int16_t * _Nonnull const * _Nullable int16ChannelData NS_RETURNS_INNER_POINTER;
@property (nonatomic, readonly) int32_t * _Nonnull const * _Nullable int32ChannelData NS_RETURNS_INNER_POINTER;
@end
NS_ASSUME_NONNULL_END
