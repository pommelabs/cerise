/* cerise: one recognized word or phrase. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(10.0))
@interface SFTranscriptionSegment : NSObject <NSCopying, NSSecureCoding>
@property (nonatomic, readonly, copy) NSString *substring;
@property (nonatomic, readonly) NSRange substringRange;
@property (nonatomic, readonly) NSTimeInterval timestamp;
@property (nonatomic, readonly) NSTimeInterval duration;
@property (nonatomic, readonly) float confidence;
@property (nonatomic, readonly) NSArray<NSString *> *alternativeSubstrings;
@end
NS_ASSUME_NONNULL_END
