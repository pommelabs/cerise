/* cerise: measurements of the speech in a recognition result. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(14.5))
@interface SFSpeechRecognitionMetadata : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly) double speakingRate;
@property (nonatomic, readonly) NSTimeInterval averagePauseDuration;
@property (nonatomic, readonly) NSTimeInterval speechStartTimestamp;
@property (nonatomic, readonly) NSTimeInterval speechDuration;
@end
NS_ASSUME_NONNULL_END
