/* cerise: a recognition result: the best transcription and alternatives. */
#import <Speech/SFTranscription.h>
#import <Speech/SFSpeechRecognitionMetadata.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface SFSpeechRecognitionResult : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, copy) SFTranscription *bestTranscription;
@property (nonatomic, readonly, copy) NSArray<SFTranscription *> *transcriptions;
@property (nonatomic, readonly, getter=isFinal) BOOL final;
@property (nonatomic, nullable, readonly) SFSpeechRecognitionMetadata *speechRecognitionMetadata API_AVAILABLE(ios(14.0));
@end
NS_ASSUME_NONNULL_END
