/* cerise: AVAudioEngine. Written from Apple's public AVFAudio
 * documentation. */
#import <AVFAudio/AVAudioNode.h>
NS_ASSUME_NONNULL_BEGIN
AVF_EXPORT NSNotificationName const AVAudioEngineConfigurationChangeNotification API_AVAILABLE(ios(8.0));
API_AVAILABLE(ios(8.0))
@interface AVAudioEngine : NSObject
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (void)attachNode:(AVAudioNode *)node;
- (void)detachNode:(AVAudioNode *)node;
- (void)connect:(AVAudioNode *)node1 to:(AVAudioNode *)node2 fromBus:(AVAudioNodeBus)bus1 toBus:(AVAudioNodeBus)bus2 format:(AVAudioFormat * _Nullable)format;
- (void)connect:(AVAudioNode *)node1 to:(AVAudioNode *)node2 format:(AVAudioFormat * _Nullable)format;
- (void)disconnectNodeInput:(AVAudioNode *)node bus:(AVAudioNodeBus)bus;
- (void)disconnectNodeInput:(AVAudioNode *)node;
- (void)disconnectNodeOutput:(AVAudioNode *)node bus:(AVAudioNodeBus)bus;
- (void)disconnectNodeOutput:(AVAudioNode *)node;
- (void)prepare;
- (BOOL)startAndReturnError:(NSError **)outError;
- (void)pause;
- (void)reset;
- (void)stop;
@property (nonatomic, readonly) AVAudioOutputNode *outputNode;
@property (nonatomic, readonly) AVAudioInputNode *inputNode;
@property (nonatomic, readonly) AVAudioMixerNode *mainMixerNode;
@property (nonatomic, readonly, getter=isRunning) BOOL running;
@property (nonatomic, readonly) NSSet<AVAudioNode *> *attachedNodes API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
