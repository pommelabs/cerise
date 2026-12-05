/* cerise: a running recognition, and its delegate. */
#import <Speech/SFSpeechRecognitionResult.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, SFSpeechRecognitionTaskState) {
    SFSpeechRecognitionTaskStateStarting = 0,
    SFSpeechRecognitionTaskStateRunning = 1,
    SFSpeechRecognitionTaskStateFinishing = 2,
    SFSpeechRecognitionTaskStateCanceling = 3,
    SFSpeechRecognitionTaskStateCompleted = 4,
} API_AVAILABLE(ios(10.0));
API_AVAILABLE(ios(10.0))
@interface SFSpeechRecognitionTask : NSObject
@property (nonatomic, readonly) SFSpeechRecognitionTaskState state;
@property (nonatomic, readonly, getter=isFinishing) BOOL finishing;
- (void)finish;
@property (nonatomic, readonly, getter=isCancelled) BOOL cancelled;
- (void)cancel;
@property (nonatomic, readonly, copy, nullable) NSError *error;
@end
API_AVAILABLE(ios(10.0))
@protocol SFSpeechRecognitionTaskDelegate <NSObject>
@optional
- (void)speechRecognitionDidDetectSpeech:(SFSpeechRecognitionTask *)task;
- (void)speechRecognitionTask:(SFSpeechRecognitionTask *)task didHypothesizeTranscription:(SFTranscription *)transcription;
- (void)speechRecognitionTask:(SFSpeechRecognitionTask *)task didFinishRecognition:(SFSpeechRecognitionResult *)recognitionResult;
- (void)speechRecognitionTaskFinishedReadingAudio:(SFSpeechRecognitionTask *)task;
- (void)speechRecognitionTaskWasCancelled:(SFSpeechRecognitionTask *)task;
- (void)speechRecognitionTask:(SFSpeechRecognitionTask *)task didFinishSuccessfully:(BOOL)successfully;
@end
NS_ASSUME_NONNULL_END
