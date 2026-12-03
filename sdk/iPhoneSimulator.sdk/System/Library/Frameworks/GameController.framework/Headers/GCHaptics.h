/* cerise: controller haptics (iOS 14): localities and the infinite
   duration. Haptic engines for a locality are CoreHaptics engines. */
#import <GameController/GCExtern.h>
NS_ASSUME_NONNULL_BEGIN
typedef NSString *GCHapticsLocality NS_TYPED_ENUM;
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityDefault API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityAll API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityHandles API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityLeftHandle API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityRightHandle API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityTriggers API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityLeftTrigger API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN GCHapticsLocality const GCHapticsLocalityRightTrigger API_AVAILABLE(ios(14.0));
GAMECONTROLLER_EXTERN const float GCHapticDurationInfinite API_AVAILABLE(ios(14.0));
API_AVAILABLE(ios(14.0))
@interface GCHaptics : NSObject
@property (readonly) NSSet<GCHapticsLocality> *supportedLocalities;
@end
NS_ASSUME_NONNULL_END
