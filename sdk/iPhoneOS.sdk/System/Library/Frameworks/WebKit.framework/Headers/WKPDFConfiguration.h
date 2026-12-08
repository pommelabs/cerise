/* cerise: WKPDFConfiguration, what part of a web view a PDF covers. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(13.4))
@interface WKPDFConfiguration : NSObject <NSCopying>
@property (nonatomic) CGRect rect API_AVAILABLE(ios(14.0));
@property (nonatomic) BOOL allowTransparentBackground API_AVAILABLE(ios(17.0));
@end
NS_ASSUME_NONNULL_END
