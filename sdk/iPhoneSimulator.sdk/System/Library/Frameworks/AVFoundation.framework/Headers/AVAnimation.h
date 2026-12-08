/* cerise: how a layer fits video into its bounds. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *AVLayerVideoGravity NS_TYPED_ENUM;
FOUNDATION_EXPORT AVLayerVideoGravity const AVLayerVideoGravityResizeAspect API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVLayerVideoGravity const AVLayerVideoGravityResizeAspectFill API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT AVLayerVideoGravity const AVLayerVideoGravityResize API_AVAILABLE(ios(4.0));
NS_ASSUME_NONNULL_END
