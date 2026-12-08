/* cerise: MXDiagnosticPayload, the diagnostics collected over a period. */
#import <Foundation/Foundation.h>
#import <MetricKit/MXDiagnostic.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(14.0))
@interface MXDiagnosticPayload : NSObject <NSSecureCoding>
@property (readonly, strong, nonatomic, nullable) NSArray<MXCPUExceptionDiagnostic *> *cpuExceptionDiagnostics;
@property (readonly, strong, nonatomic, nullable) NSArray<MXDiskWriteExceptionDiagnostic *> *diskWriteExceptionDiagnostics;
@property (readonly, strong, nonatomic, nullable) NSArray<MXHangDiagnostic *> *hangDiagnostics;
@property (readonly, strong, nonatomic, nullable) NSArray<MXAppLaunchDiagnostic *> *appLaunchDiagnostics API_AVAILABLE(ios(16.0));
@property (readonly, strong, nonatomic, nullable) NSArray<MXCrashDiagnostic *> *crashDiagnostics;
@property (readonly, strong, nonatomic) NSDate *timeStampBegin;
@property (readonly, strong, nonatomic) NSDate *timeStampEnd;
- (NSData *)JSONRepresentation;
- (NSDictionary *)dictionaryRepresentation;
@end
NS_ASSUME_NONNULL_END
