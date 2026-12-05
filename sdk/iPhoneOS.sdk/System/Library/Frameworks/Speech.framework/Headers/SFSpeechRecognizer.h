/* cerise: SFSpeechRecognizer, its authorization and its delegate. */
#import <Speech/SFSpeechRecognitionRequest.h>
#import <Speech/SFSpeechRecognitionTask.h>
NS_ASSUME_NONNULL_BEGIN
@class SFSpeechRecognizer;
typedef NS_ENUM(NSInteger, SFSpeechRecognizerAuthorizationStatus) {
    SFSpeechRecognizerAuthorizationStatusNotDetermined = 0,
    SFSpeechRecognizerAuthorizationStatusDenied = 1,
    SFSpeechRecognizerAuthorizationStatusRestricted = 2,
    SFSpeechRecognizerAuthorizationStatusAuthorized = 3,
} API_AVAILABLE(ios(10.0));
API_AVAILABLE(ios(10.0))
@protocol SFSpeechRecognizerDelegate <NSObject>
@optional
- (void)speechRecognizer:(SFSpeechRecognizer *)speechRecognizer availabilityDidChange:(BOOL)available;
@end
API_AVAILABLE(ios(10.0))
@interface SFSpeechRecognizer : NSObject
+ (NSSet<NSLocale *> *)supportedLocales;
+ (SFSpeechRecognizerAuthorizationStatus)authorizationStatus;
+ (void)requestAuthorization:(void (^)(SFSpeechRecognizerAuthorizationStatus status))handler;
- (nullable instancetype)init;
- (nullable instancetype)initWithLocale:(NSLocale *)locale NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly, getter=isAvailable) BOOL available;
@property (nonatomic, readonly, copy) NSLocale *locale;
@property (nonatomic) BOOL supportsOnDeviceRecognition API_AVAILABLE(ios(13.0));
@property (nonatomic, weak, nullable) id<SFSpeechRecognizerDelegate> delegate;
@property (nonatomic) SFSpeechRecognitionTaskHint defaultTaskHint;
@property (nonatomic, strong) NSOperationQueue *queue;
- (SFSpeechRecognitionTask *)recognitionTaskWithRequest:(SFSpeechRecognitionRequest *)request resultHandler:(void (^)(SFSpeechRecognitionResult * _Nullable result, NSError * _Nullable error))resultHandler;
- (SFSpeechRecognitionTask *)recognitionTaskWithRequest:(SFSpeechRecognitionRequest *)request delegate:(id<SFSpeechRecognitionTaskDelegate>)delegate;
@end
NS_ASSUME_NONNULL_END
