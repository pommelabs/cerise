/* cerise: MXDiagnostic and its kinds: crashes, hangs, CPU and disk-write
   exceptions and slow launches. */
#import <Foundation/Foundation.h>
#import <MetricKit/MXMetaData.h>
#import <MetricKit/MXCallStackTree.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(14.0))
@interface MXDiagnostic : NSObject <NSSecureCoding>
@property (readonly, strong, nonatomic) MXMetaData *metaData;
@property (readonly, strong, nonatomic) NSString *applicationVersion;
@property (readonly, strong, nonatomic, nullable) NSString *signpostData API_AVAILABLE(ios(17.0));
- (NSData *)JSONRepresentation;
- (NSDictionary *)dictionaryRepresentation;
@end
API_AVAILABLE(ios(14.0))
@interface MXCrashDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic, nullable) NSString *terminationReason;
@property (readonly, strong, nonatomic, nullable) NSString *virtualMemoryRegionInfo;
@property (readonly, strong, nonatomic, nullable) NSNumber *exceptionType;
@property (readonly, strong, nonatomic, nullable) NSNumber *exceptionCode;
@property (readonly, strong, nonatomic, nullable) NSNumber *signal;
@end
API_AVAILABLE(ios(14.0))
@interface MXHangDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *hangDuration;
@end
API_AVAILABLE(ios(14.0))
@interface MXCPUExceptionDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *totalCPUTime;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *totalSampledTime;
@end
API_AVAILABLE(ios(14.0))
@interface MXDiskWriteExceptionDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitInformationStorage *> *totalWritesCaused;
@end
API_AVAILABLE(ios(16.0))
@interface MXAppLaunchDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *launchDuration;
@end
NS_ASSUME_NONNULL_END
