/* cerise: haptic events, parameters and patterns. */
#import <Foundation/Foundation.h>
NS_ASSUME_NONNULL_BEGIN
#ifdef __cplusplus
#define CH_EXPORT extern "C" __attribute__((visibility("default")))
#else
#define CH_EXPORT extern __attribute__((visibility("default")))
#endif
typedef NSString *CHHapticEventType NS_TYPED_ENUM;
CH_EXPORT CHHapticEventType const CHHapticEventTypeHapticTransient API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventType const CHHapticEventTypeHapticContinuous API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventType const CHHapticEventTypeAudioContinuous API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventType const CHHapticEventTypeAudioCustom API_AVAILABLE(ios(13.0));
typedef NSString *CHHapticEventParameterID NS_TYPED_ENUM;
CH_EXPORT CHHapticEventParameterID const CHHapticEventParameterIDHapticIntensity API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventParameterID const CHHapticEventParameterIDHapticSharpness API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventParameterID const CHHapticEventParameterIDAttackTime API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventParameterID const CHHapticEventParameterIDDecayTime API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventParameterID const CHHapticEventParameterIDReleaseTime API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticEventParameterID const CHHapticEventParameterIDSustained API_AVAILABLE(ios(13.0));
typedef NSString *CHHapticDynamicParameterID NS_TYPED_ENUM;
CH_EXPORT CHHapticDynamicParameterID const CHHapticDynamicParameterIDHapticIntensityControl API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticDynamicParameterID const CHHapticDynamicParameterIDHapticSharpnessControl API_AVAILABLE(ios(13.0));
typedef NSString *CHHapticPatternKey NS_TYPED_ENUM;
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyVersion API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyPattern API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyEvent API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyEventType API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyTime API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyEventDuration API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyEventParameters API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyParameter API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyParameterID API_AVAILABLE(ios(13.0));
CH_EXPORT CHHapticPatternKey const CHHapticPatternKeyParameterValue API_AVAILABLE(ios(13.0));
API_AVAILABLE(ios(13.0))
@interface CHHapticEventParameter : NSObject
@property (readonly) CHHapticEventParameterID parameterID;
@property (readwrite) float value;
- (instancetype)initWithParameterID:(CHHapticEventParameterID)parameterID value:(float)value;
@end
API_AVAILABLE(ios(13.0))
@interface CHHapticDynamicParameter : NSObject
@property (readonly) CHHapticDynamicParameterID parameterID;
@property (readwrite) float value;
@property (readwrite) NSTimeInterval relativeTime;
- (instancetype)initWithParameterID:(CHHapticDynamicParameterID)parameterID value:(float)value relativeTime:(NSTimeInterval)time;
@end
API_AVAILABLE(ios(13.0))
@interface CHHapticEvent : NSObject
@property (readonly) CHHapticEventType type;
@property (readonly) NSArray<CHHapticEventParameter *> *eventParameters;
@property (readwrite) NSTimeInterval relativeTime;
@property (readwrite) NSTimeInterval duration;
- (instancetype)initWithEventType:(CHHapticEventType)type parameters:(NSArray<CHHapticEventParameter *> *)eventParams relativeTime:(NSTimeInterval)time;
- (instancetype)initWithEventType:(CHHapticEventType)type parameters:(NSArray<CHHapticEventParameter *> *)eventParams relativeTime:(NSTimeInterval)time duration:(NSTimeInterval)duration;
@end
API_AVAILABLE(ios(13.0))
@interface CHHapticPattern : NSObject
@property (readonly) NSTimeInterval duration;
- (nullable instancetype)initWithEvents:(NSArray<CHHapticEvent *> *)events parameters:(NSArray<CHHapticDynamicParameter *> *)parameters error:(NSError **)outError;
- (nullable instancetype)initWithDictionary:(NSDictionary<CHHapticPatternKey, id> *)patternDict error:(NSError **)outError;
@end
NS_ASSUME_NONNULL_END
