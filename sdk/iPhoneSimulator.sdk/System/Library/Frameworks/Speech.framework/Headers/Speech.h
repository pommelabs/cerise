/* cerise: Speech umbrella. Speech recognition requests, tasks and results.
 * Written from Apple's public Speech documentation
 * (developer.apple.com/documentation/speech). cerise has no recognizer:
 * recognizers report that they are unavailable. */
#import <Foundation/Foundation.h>
#import <AVFAudio/AVFAudio.h>
#import <Speech/SFErrors.h>
#import <Speech/SFSpeechRecognitionTaskHint.h>
#import <Speech/SFTranscriptionSegment.h>
#import <Speech/SFTranscription.h>
#import <Speech/SFSpeechRecognitionMetadata.h>
#import <Speech/SFSpeechRecognitionResult.h>
#import <Speech/SFSpeechRecognitionRequest.h>
#import <Speech/SFSpeechRecognitionTask.h>
#import <Speech/SFSpeechRecognizer.h>
