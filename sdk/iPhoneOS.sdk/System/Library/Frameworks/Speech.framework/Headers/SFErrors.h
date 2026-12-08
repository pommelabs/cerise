/* cerise: Speech's error domain. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
extern NSErrorDomain const SFSpeechErrorDomain API_AVAILABLE(ios(17.0));
typedef NS_ERROR_ENUM(SFSpeechErrorDomain, SFSpeechErrorCode) {
    SFSpeechErrorCodeInternalServiceError = 1,
    SFSpeechErrorCodeAudioReadFailed = 2,
    SFSpeechErrorCodeUndefinedTemplateClassName = 7,
    SFSpeechErrorCodeMalformedSupplementalModel = 8,
    SFSpeechErrorCodeTimeout = 12,
    SFSpeechErrorCodeMissingParameter = 13,
} API_AVAILABLE(ios(14.5));
NS_ASSUME_NONNULL_END
