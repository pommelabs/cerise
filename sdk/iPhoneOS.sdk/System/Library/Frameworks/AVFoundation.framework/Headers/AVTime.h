/* cerise: CMTime in NSValue. Written from Apple's
   AVFoundation documentation. */
#import <Foundation/Foundation.h>
#import <CoreMedia/CMTime.h>
NS_ASSUME_NONNULL_BEGIN
@interface NSValue (NSValueCMTimeExtensions)
+ (NSValue *)valueWithCMTime:(CMTime)time NS_SWIFT_NAME(init(time:));
@property (readonly) CMTime CMTimeValue NS_SWIFT_NAME(timeValue);
@end
NS_ASSUME_NONNULL_END
