/* cerise: SKRequest, the base of StoreKit's App Store requests. */
#import <StoreKit/StoreKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol SKRequestDelegate;
API_AVAILABLE(ios(3.0))
@interface SKRequest : NSObject
@property (nonatomic, weak, nullable) id<SKRequestDelegate> delegate;
- (void)cancel;
- (void)start;
@end

@protocol SKRequestDelegate <NSObject>
@optional
- (void)requestDidFinish:(SKRequest *)request API_AVAILABLE(ios(3.0));
- (void)request:(SKRequest *)request didFailWithError:(NSError *)error API_AVAILABLE(ios(3.0));
@end
NS_ASSUME_NONNULL_END
