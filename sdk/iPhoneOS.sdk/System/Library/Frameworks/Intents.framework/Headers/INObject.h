/* cerise: INObject, the base class of a custom intent's custom types. */
#import <Intents/IntentsDefines.h>
#import <Intents/INImage.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(13.0))
@interface INObject : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithIdentifier:(nullable NSString *)identifier displayString:(NSString *)displayString pronunciationHint:(nullable NSString *)pronunciationHint;
- (instancetype)initWithIdentifier:(nullable NSString *)identifier displayString:(NSString *)displayString;
- (instancetype)initWithIdentifier:(nullable NSString *)identifier displayString:(NSString *)displayString subtitleString:(nullable NSString *)subtitleString displayImage:(nullable INImage *)displayImage API_AVAILABLE(ios(14.0));
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *identifier;
@property (readonly, copy, NS_NONATOMIC_IOSONLY) NSString *displayString;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *pronunciationHint;
@property (readwrite, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *subtitleString API_AVAILABLE(ios(14.0));
@property (readwrite, copy, nullable, NS_NONATOMIC_IOSONLY) INImage *displayImage API_AVAILABLE(ios(14.0));
@end
NS_ASSUME_NONNULL_END
