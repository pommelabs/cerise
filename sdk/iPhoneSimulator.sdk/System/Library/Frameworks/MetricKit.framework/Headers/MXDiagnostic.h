/* cerise: MXDiagnostic and its kinds: crashes, hangs, CPU and disk-write
   exceptions and slow launches. */
#import <Foundation/Foundation.h>
#import <MetricKit/MXMetaData.h>
#import <MetricKit/MXCallStackTree.h>
NS_ASSUME_NONNULL_BEGIN
@interface MXDiagnostic : NSObject <NSSecureCoding>
@property (readonly, strong, nonatomic) MXMetaData *metaData;
@property (readonly, strong, nonatomic) NSString *applicationVersion;
@property (readonly, strong, nonatomic, nullable) NSString *signpostData;
- (NSData *)JSONRepresentation;
- (NSDictionary *)dictionaryRepresentation;
@end
@interface MXCrashDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic, nullable) NSString *terminationReason;
@property (readonly, strong, nonatomic, nullable) NSString *virtualMemoryRegionInfo;
@property (readonly, strong, nonatomic, nullable) NSNumber *exceptionType;
@property (readonly, strong, nonatomic, nullable) NSNumber *exceptionCode;
@property (readonly, strong, nonatomic, nullable) NSNumber *signal;
@end
@interface MXHangDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *hangDuration;
@end
@interface MXCPUExceptionDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *totalCPUTime;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *totalSampledTime;
@end
@interface MXDiskWriteExceptionDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitInformationStorage *> *totalWritesCaused;
@end
@interface MXAppLaunchDiagnostic : MXDiagnostic
@property (readonly, strong, nonatomic) MXCallStackTree *callStackTree;
@property (readonly, strong, nonatomic) NSMeasurement<NSUnitDuration *> *launchDuration;
@end
NS_ASSUME_NONNULL_END
