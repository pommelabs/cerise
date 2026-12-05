/* cerise: a transcription of recognized speech. */
#import <Speech/SFTranscriptionSegment.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface SFTranscription : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, copy) NSString *formattedString;
@property (nonatomic, readonly, copy) NSArray<SFTranscriptionSegment *> *segments;
@end
NS_ASSUME_NONNULL_END
