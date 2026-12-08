/* cerise: CMTime in NSValue. Written from Apple's
   AVFoundation documentation. */
#import <Foundation/Foundation.h>
#import <CoreMedia/CMTime.h>
NS_ASSUME_NONNULL_BEGIN
@interface NSValue (NSValueCMTimeExtensions)
+ (NSValue *)valueWithCMTime:(CMTime)time NS_SWIFT_NAME(init(time:)) API_AVAILABLE(ios(4.0));
@property (readonly) CMTime CMTimeValue NS_SWIFT_NAME(timeValue) API_AVAILABLE(ios(4.0));
@end
NS_ASSUME_NONNULL_END
