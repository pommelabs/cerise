/* cerise: INShortcut, an action a user can run from Siri: an intent or an
   NSUserActivity. Swift sees it as the INShortcut enum
   (swift/overlays/Intents/INShortcut.swift); see Intents.apinotes. */
#import <Intents/INIntent.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(12.0))
@interface INShortcut : NSObject <NSSecureCoding, NSCopying>
@property (readonly, strong, nullable, NS_NONATOMIC_IOSONLY) INIntent *intent;
@property (readonly, strong, nullable, NS_NONATOMIC_IOSONLY) NSUserActivity *userActivity;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
- (nullable instancetype)initWithIntent:(INIntent *)intent;
- (instancetype)initWithUserActivity:(NSUserActivity *)userActivity;
@end
NS_ASSUME_NONNULL_END
