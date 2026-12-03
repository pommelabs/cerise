/* cerise: NSExtensionRequestHandling, which an extension's principal
   object adopts to receive its request. */
#import <Foundation/NSObject.h>
NS_ASSUME_NONNULL_BEGIN
@class NSExtensionContext;
API_AVAILABLE(ios(8.0))
@protocol NSExtensionRequestHandling <NSObject>
@required
- (void)beginRequestWithExtensionContext:(NSExtensionContext *)context;
@end
NS_ASSUME_NONNULL_END
