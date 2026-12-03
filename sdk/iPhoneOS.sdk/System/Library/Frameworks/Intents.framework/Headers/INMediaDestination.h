/* cerise: INMediaDestination, where an added media item should go. */
#import <Intents/IntentsDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, INMediaDestinationType) {
    INMediaDestinationTypeUnknown = 0,
    INMediaDestinationTypeLibrary,
    INMediaDestinationTypePlaylist,
} API_AVAILABLE(ios(14.0));
INTENTS_EXTERN API_AVAILABLE(ios(14.0))
@interface INMediaDestination : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)libraryDestination;
+ (instancetype)playlistDestinationWithName:(NSString *)playlistName;
@property (readonly, assign, NS_NONATOMIC_IOSONLY) INMediaDestinationType mediaDestinationType;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *playlistName;
@end
NS_ASSUME_NONNULL_END
