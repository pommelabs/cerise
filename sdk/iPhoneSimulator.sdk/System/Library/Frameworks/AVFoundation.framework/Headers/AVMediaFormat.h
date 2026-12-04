/* cerise: AVFoundation's media types. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *AVMediaType NS_EXTENSIBLE_STRING_ENUM;
FOUNDATION_EXPORT AVMediaType const AVMediaTypeVideo API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeAudio API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeText API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeClosedCaption API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeSubtitle API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeTimecode API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeMetadata API_AVAILABLE(ios(6.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeMuxed API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVMediaType const AVMediaTypeDepthData API_AVAILABLE(ios(11.0));
NS_ASSUME_NONNULL_END
