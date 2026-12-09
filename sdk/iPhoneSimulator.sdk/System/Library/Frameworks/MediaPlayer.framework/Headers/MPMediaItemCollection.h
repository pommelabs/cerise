/* cerise: MPMediaItemCollection, a sorted set of media items, such as
 * an album or the items a media picker returns.
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpmediaitemcollection).
 */
#import <MediaPlayer/MPMediaItem.h>
NS_ASSUME_NONNULL_BEGIN
@interface MPMediaItemCollection : MPMediaEntity
+ (MPMediaItemCollection *)collectionWithItems:(NSArray<MPMediaItem *> *)items;
- (instancetype)initWithItems:(NSArray<MPMediaItem *> *)items NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly) NSArray<MPMediaItem *> *items;
@property (nonatomic, readonly, nullable) MPMediaItem *representativeItem;
@property (nonatomic, readonly) NSUInteger count;
@property (nonatomic, readonly) MPMediaType mediaTypes;
@end
NS_ASSUME_NONNULL_END
