/* cerise: ASIdentifierManager, the advertising identifier. As on a device
   where tracking isn't allowed, the identifier is all zeros. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN

API_AVAILABLE(ios(6.0))
@interface ASIdentifierManager : NSObject
+ (ASIdentifierManager *)sharedManager NS_SWIFT_NAME(shared());
@property (nonatomic, readonly) NSUUID *advertisingIdentifier;
@property (nonatomic, readonly, getter=isAdvertisingTrackingEnabled) BOOL advertisingTrackingEnabled API_DEPRECATED("Use the AppTrackingTransparency framework's authorization status", ios(6.0, 14.0));
@end

NS_ASSUME_NONNULL_END
