/* cerise: NSProcessInfo. */
#import <Foundation/NSObject.h>
#import <Foundation/NSDate.h>
#import <Foundation/NSNotification.h>
@class NSArray<ObjectType>, NSString, NSDictionary<KeyType, ObjectType>;
NS_ASSUME_NONNULL_BEGIN
typedef struct {
    NSInteger majorVersion;
    NSInteger minorVersion;
    NSInteger patchVersion;
} NSOperatingSystemVersion;
typedef NS_OPTIONS(uint64_t, NSActivityOptions) {
    NSActivityIdleDisplaySleepDisabled = 0x10000000000,
    NSActivityIdleSystemSleepDisabled = 0x100000,
    NSActivitySuddenTerminationDisabled = 0x4000,
    NSActivityAutomaticTerminationDisabled = 0x8000,
    NSActivityUserInitiated = 0xffffff,
    NSActivityUserInitiatedAllowingIdleSystemSleep = 0xefffff,
    NSActivityBackground = 255,
    NSActivityLatencyCritical = 0xff00000000,
};
typedef NS_ENUM(NSInteger, NSProcessInfoThermalState) {
    NSProcessInfoThermalStateNominal = 0,
    NSProcessInfoThermalStateFair = 1,
    NSProcessInfoThermalStateSerious = 2,
    NSProcessInfoThermalStateCritical = 3,
};
@interface NSProcessInfo : NSObject
@property (class, readonly, strong) NSProcessInfo *processInfo;
@property (readonly, copy) NSDictionary<NSString *, NSString *> *environment;
@property (readonly, copy) NSArray<NSString *> *arguments;
@property (readonly, copy) NSString *hostName;
@property (copy) NSString *processName;
@property (readonly) int processIdentifier;
@property (readonly, copy) NSString *globallyUniqueString;
@property (readonly, copy) NSString *operatingSystemVersionString;
@property (readonly) NSOperatingSystemVersion operatingSystemVersion;
@property (readonly) NSUInteger processorCount;
@property (readonly) NSUInteger activeProcessorCount;
@property (readonly) unsigned long long physicalMemory;
- (BOOL)isOperatingSystemAtLeastVersion:(NSOperatingSystemVersion)version;
@property (readonly) NSTimeInterval systemUptime;
@property (readonly, getter=isMacCatalystApp) BOOL macCatalystApp;
@property (readonly, getter=isiOSAppOnMac) BOOL iOSAppOnMac;
@end
@interface NSProcessInfo (NSProcessInfoActivity)
- (id <NSObject>)beginActivityWithOptions:(NSActivityOptions)options reason:(NSString *)reason;
- (void)endActivity:(id <NSObject>)activity;
- (void)performActivityWithOptions:(NSActivityOptions)options reason:(NSString *)reason usingBlock:(void (^)(void))block;
- (void)performExpiringActivityWithReason:(NSString *)reason usingBlock:(void (^)(BOOL expired))block;
@end
@interface NSProcessInfo (NSProcessInfoThermalState)
@property (readonly) NSProcessInfoThermalState thermalState;
@end
@interface NSProcessInfo (NSProcessInfoPowerState)
@property (readonly, getter=isLowPowerModeEnabled) BOOL lowPowerModeEnabled;
@end
FOUNDATION_EXTERN NSNotificationName const NSProcessInfoThermalStateDidChangeNotification API_AVAILABLE(ios(11.0));
FOUNDATION_EXTERN NSNotificationName const NSProcessInfoPowerStateDidChangeNotification API_AVAILABLE(ios(9.0));
/* Device certifications and performance profiles (iOS 26). */
typedef NSInteger NSDeviceCertification NS_TYPED_EXTENSIBLE_ENUM;
FOUNDATION_EXTERN const NSDeviceCertification NSDeviceCertificationiPhonePerformanceGaming API_AVAILABLE(ios(26.0));
typedef NSInteger NSProcessPerformanceProfile NS_TYPED_EXTENSIBLE_ENUM;
FOUNDATION_EXTERN const NSProcessPerformanceProfile NSProcessPerformanceProfileDefault API_AVAILABLE(ios(26.0));
FOUNDATION_EXTERN const NSProcessPerformanceProfile NSProcessPerformanceProfileSustained API_AVAILABLE(ios(26.0));
@interface NSProcessInfo (NSProcessInfoPerformanceProfile)
- (BOOL)isDeviceCertifiedFor:(NSDeviceCertification)performanceTier API_AVAILABLE(ios(26.0));
- (BOOL)hasPerformanceProfile:(NSProcessPerformanceProfile)performanceProfile API_AVAILABLE(ios(26.0));
@end
FOUNDATION_EXTERN NSNotificationName const NSProcessInfoPerformanceProfileDidChangeNotification API_AVAILABLE(ios(26.0));
NS_ASSUME_NONNULL_END
