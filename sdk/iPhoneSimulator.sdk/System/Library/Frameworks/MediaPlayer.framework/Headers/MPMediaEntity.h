/* cerise: MPMediaEntity, the common superclass of media items and
 * collections in the device's media library.
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpmediaentity).
 */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef uint64_t MPMediaEntityPersistentID;
API_AVAILABLE(ios(4.2))
@interface MPMediaEntity : NSObject <NSSecureCoding>
+ (BOOL)canFilterByProperty:(NSString *)property;
- (void)enumerateValuesForProperties:(NSSet<NSString *> *)properties usingBlock:(void (^)(NSString *property, id value, BOOL *stop))block API_AVAILABLE(ios(4.0));
- (nullable id)objectForKeyedSubscript:(id)key API_AVAILABLE(ios(8.0));
- (nullable id)valueForProperty:(NSString *)property;
@property (nonatomic, readonly) MPMediaEntityPersistentID persistentID API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
