/* cerise: MXMetricManager, which delivers metric and diagnostic payloads to
   the subscribers an app adds. */
#import <Foundation/Foundation.h>
#import <MetricKit/MXMetricPayload.h>
#import <MetricKit/MXDiagnosticPayload.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MXMetricManagerSubscriber <NSObject>
@optional
- (void)didReceiveMetricPayloads:(NSArray<MXMetricPayload *> *)payloads NS_SWIFT_NAME(didReceive(_:));
- (void)didReceiveDiagnosticPayloads:(NSArray<MXDiagnosticPayload *> *)payloads NS_SWIFT_NAME(didReceive(_:));
@end
API_AVAILABLE(ios(13.0))
@interface MXMetricManager : NSObject
@property (class, readonly, strong) MXMetricManager *sharedManager NS_SWIFT_NAME(shared);
@property (readonly, nonatomic, strong) NSArray<MXMetricPayload *> *pastPayloads;
@property (readonly, nonatomic, strong) NSArray<MXDiagnosticPayload *> *pastDiagnosticPayloads API_AVAILABLE(ios(14.0));
- (void)addSubscriber:(id<MXMetricManagerSubscriber>)subscriber NS_SWIFT_NAME(add(_:));
- (void)removeSubscriber:(id<MXMetricManagerSubscriber>)subscriber NS_SWIFT_NAME(remove(_:));
@end
NS_ASSUME_NONNULL_END
