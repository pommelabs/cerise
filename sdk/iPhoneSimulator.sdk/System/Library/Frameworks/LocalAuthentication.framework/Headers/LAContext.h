/* cerise: LAContext, which evaluates an authentication policy (biometrics
   or the device passcode). */
#import <Foundation/Foundation.h>
#import <LocalAuthentication/LAError.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, LAPolicy) {
    LAPolicyDeviceOwnerAuthenticationWithBiometrics = 1,
    LAPolicyDeviceOwnerAuthentication = 2,
    LAPolicyDeviceOwnerAuthenticationWithCompanion API_AVAILABLE(ios(18.0)) = 3,
    LAPolicyDeviceOwnerAuthenticationWithBiometricsOrCompanion API_AVAILABLE(ios(18.0)) = 4,
} API_AVAILABLE(ios(8.0));
typedef NS_ENUM(NSInteger, LABiometryType) {
    LABiometryTypeNone NS_SWIFT_NAME(none) = 0,
    LABiometryNone NS_SWIFT_NAME(LABiometryNone) API_DEPRECATED_WITH_REPLACEMENT("LABiometryTypeNone", ios(11.0, 11.2)) = LABiometryTypeNone,
    LABiometryTypeTouchID NS_SWIFT_NAME(touchID) = 1,
    LABiometryTypeFaceID NS_SWIFT_NAME(faceID) = 2,
    LABiometryTypeOpticID API_AVAILABLE(ios(17.0)) NS_SWIFT_NAME(opticID) = 4,
} API_AVAILABLE(ios(11.0));
typedef NS_ENUM(NSInteger, LACredentialType) {
    LACredentialTypeApplicationPassword = 0,
} API_AVAILABLE(ios(9.0));
extern const NSTimeInterval LATouchIDAuthenticationMaximumAllowableReuseDuration API_AVAILABLE(ios(9.0));
API_AVAILABLE(ios(8.0))
@interface LAContext : NSObject
- (BOOL)canEvaluatePolicy:(LAPolicy)policy error:(NSError * __autoreleasing *)error __attribute__((swift_error(none)));
- (void)evaluatePolicy:(LAPolicy)policy localizedReason:(NSString *)localizedReason reply:(void (^)(BOOL success, NSError *__nullable error))reply;
- (void)invalidate API_AVAILABLE(ios(9.0));
- (BOOL)setCredential:(nullable NSData *)credential type:(LACredentialType)type API_AVAILABLE(ios(9.0));
- (BOOL)isCredentialSet:(LACredentialType)type API_AVAILABLE(ios(9.0));
@property (nonatomic, nullable, copy) NSString *localizedFallbackTitle;
@property (nonatomic, nullable, copy) NSString *localizedCancelTitle API_AVAILABLE(ios(10.0));
@property (nonatomic, nullable, copy) NSString *localizedReason API_AVAILABLE(ios(11.0));
@property (nonatomic, nullable, readonly) NSData *evaluatedPolicyDomainState API_AVAILABLE(ios(9.0));
@property (nonatomic) NSTimeInterval touchIDAuthenticationAllowableReuseDuration API_AVAILABLE(ios(9.0));
@property (nonatomic) BOOL interactionNotAllowed API_AVAILABLE(ios(11.0));
@property (nonatomic, readonly) LABiometryType biometryType API_AVAILABLE(ios(11.0));
@end
NS_ASSUME_NONNULL_END
