/* cerise: AVAudioNode and the engine's built-in nodes. Written from Apple's
 * public AVFAudio documentation. */
#import <AVFAudio/AVAudioBuffer.h>
#import <AVFAudio/AVAudioTime.h>
NS_ASSUME_NONNULL_BEGIN
@class AVAudioEngine;
typedef void (^AVAudioNodeTapBlock)(AVAudioPCMBuffer *buffer, AVAudioTime *when);
API_AVAILABLE(ios(8.0))
@interface AVAudioNode : NSObject
- (void)reset;
- (AVAudioFormat *)inputFormatForBus:(AVAudioNodeBus)bus;
- (AVAudioFormat *)outputFormatForBus:(AVAudioNodeBus)bus;
- (nullable NSString *)nameForInputBus:(AVAudioNodeBus)bus;
- (nullable NSString *)nameForOutputBus:(AVAudioNodeBus)bus;
- (void)installTapOnBus:(AVAudioNodeBus)bus bufferSize:(AVAudioFrameCount)bufferSize format:(AVAudioFormat * _Nullable)format block:(AVAudioNodeTapBlock)tapBlock;
- (void)removeTapOnBus:(AVAudioNodeBus)bus;
@property (nonatomic, readonly, nullable) AVAudioEngine *engine;
@property (nonatomic, readonly) NSUInteger numberOfInputs;
@property (nonatomic, readonly) NSUInteger numberOfOutputs;
@property (nonatomic, readonly, nullable) AVAudioTime *lastRenderTime;
@property (nonatomic, readonly) NSTimeInterval latency API_AVAILABLE(ios(13.0));
@property (nonatomic, readonly) NSTimeInterval outputPresentationLatency API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(8.0))
@interface AVAudioIONode : AVAudioNode
@property (nonatomic, readonly) NSTimeInterval presentationLatency;
@property (nonatomic, readonly, getter=isVoiceProcessingEnabled) BOOL voiceProcessingEnabled API_AVAILABLE(ios(13.0));
- (BOOL)setVoiceProcessingEnabled:(BOOL)enabled error:(NSError **)outError API_AVAILABLE(ios(13.0));
- (instancetype)init NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(8.0))
@interface AVAudioInputNode : AVAudioIONode
@property (nonatomic, getter=isVoiceProcessingBypassed) BOOL voiceProcessingBypassed API_AVAILABLE(ios(13.0));
@property (nonatomic, getter=isVoiceProcessingAGCEnabled) BOOL voiceProcessingAGCEnabled API_AVAILABLE(ios(13.0));
@property (nonatomic, getter=isVoiceProcessingInputMuted) BOOL voiceProcessingInputMuted API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(8.0))
@interface AVAudioOutputNode : AVAudioIONode
@end
API_AVAILABLE(ios(8.0))
@interface AVAudioMixerNode : AVAudioNode
- (instancetype)init NS_DESIGNATED_INITIALIZER;
@property (nonatomic) float outputVolume;
@property (nonatomic, readonly) AVAudioNodeBus nextAvailableInputBus;
@end
API_AVAILABLE(ios(8.0))
@interface AVAudioPlayerNode : AVAudioNode
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (void)scheduleBuffer:(AVAudioPCMBuffer *)buffer completionHandler:(AVAudioNodeCompletionHandler _Nullable)completionHandler;
- (void)scheduleBuffer:(AVAudioPCMBuffer *)buffer atTime:(AVAudioTime * _Nullable)when options:(NSUInteger)options completionHandler:(AVAudioNodeCompletionHandler _Nullable)completionHandler;
- (void)play;
- (void)playAtTime:(AVAudioTime * _Nullable)when;
- (void)stop;
- (void)pause;
@property (nonatomic, readonly) BOOL playing;
@property (nonatomic) float volume;
@end
NS_ASSUME_NONNULL_END
