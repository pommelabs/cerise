/* cerise: MTLEvent and MTLSharedEvent, GPU synchronisation points. From
   Apple's Metal documentation. */
#import <Metal/MTLDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MTLDevice;
@protocol MTLSharedEvent;
@class MTLSharedEventListener;
API_AVAILABLE(ios(12.0))
@protocol MTLEvent <NSObject>
@property (nullable, readonly) id<MTLDevice> device;
@property (nullable, copy, atomic) NSString *label;
@end
typedef void (^MTLSharedEventNotificationBlock)(id<MTLSharedEvent>, uint64_t value);
MTL_EXPORT API_AVAILABLE(ios(12.0))
@interface MTLSharedEventHandle : NSObject <NSSecureCoding>
@property (readonly, nullable) NSString *label;
@end
API_AVAILABLE(ios(12.0))
@protocol MTLSharedEvent <MTLEvent>
- (void)notifyListener:(MTLSharedEventListener *)listener atValue:(uint64_t)value block:(MTLSharedEventNotificationBlock)block;
- (MTLSharedEventHandle *)newSharedEventHandle NS_SWIFT_NAME(makeSharedEventHandle());
- (BOOL)waitUntilSignaledValue:(uint64_t)value timeoutMS:(uint64_t)milliseconds API_AVAILABLE(ios(17.0));
@property (readwrite) uint64_t signaledValue;
@end
API_AVAILABLE(ios(10.0))
@protocol MTLFence <NSObject>
@property (nonnull, readonly) id<MTLDevice> device;
@property (nullable, copy, atomic) NSString *label;
@end
NS_ASSUME_NONNULL_END
