/* cerise: recognition requests, from a file or from audio buffers. */
#import <AVFAudio/AVFAudio.h>
#import <Speech/SFSpeechRecognitionTaskHint.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface SFSpeechRecognitionRequest : NSObject
@property (nonatomic) SFSpeechRecognitionTaskHint taskHint;
@property (nonatomic) BOOL shouldReportPartialResults;
@property (nonatomic, copy) NSArray<NSString *> *contextualStrings;
@property (nonatomic) BOOL requiresOnDeviceRecognition API_AVAILABLE(ios(13.0));
@property (nonatomic) BOOL addsPunctuation API_AVAILABLE(ios(16.0));
@end
API_AVAILABLE(ios(10.0))
@interface SFSpeechURLRecognitionRequest : SFSpeechRecognitionRequest
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithURL:(NSURL *)URL NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly, copy) NSURL *URL;
@end
API_AVAILABLE(ios(10.0))
@interface SFSpeechAudioBufferRecognitionRequest : SFSpeechRecognitionRequest
@property (nonatomic, readonly) AVAudioFormat *nativeAudioFormat;
- (void)appendAudioPCMBuffer:(AVAudioPCMBuffer *)audioPCMBuffer;
- (void)endAudio;
@end
NS_ASSUME_NONNULL_END
