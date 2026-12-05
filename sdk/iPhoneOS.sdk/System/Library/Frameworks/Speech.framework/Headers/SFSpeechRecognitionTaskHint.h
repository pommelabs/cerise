/* cerise: what kind of speech a recognition task expects. */
#import <Foundation/Foundation.h>
typedef NS_ENUM(NSInteger, SFSpeechRecognitionTaskHint) {
    SFSpeechRecognitionTaskHintUnspecified = 0,
    SFSpeechRecognitionTaskHintDictation = 1,
    SFSpeechRecognitionTaskHintSearch = 2,
    SFSpeechRecognitionTaskHintConfirmation = 3,
} API_AVAILABLE(ios(10.0));
