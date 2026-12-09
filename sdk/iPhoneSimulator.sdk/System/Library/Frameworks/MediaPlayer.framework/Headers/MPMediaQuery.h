/* cerise: MPMediaQuery, a query of the device's media library, its
 * grouping, and the property predicates that filter it.
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpmediaquery and
 * mpmediapropertypredicate).
 */
#import <MediaPlayer/MPMediaItemCollection.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, MPMediaGrouping) {
	MPMediaGroupingTitle,
	MPMediaGroupingAlbum,
	MPMediaGroupingArtist,
	MPMediaGroupingAlbumArtist,
	MPMediaGroupingComposer,
	MPMediaGroupingGenre,
	MPMediaGroupingPlaylist,
	MPMediaGroupingPodcastTitle,
};
typedef NS_ENUM(NSInteger, MPMediaPredicateComparison) {
	MPMediaPredicateComparisonEqualTo,
	MPMediaPredicateComparisonContains,
};
@interface MPMediaPredicate : NSObject <NSSecureCoding>
@end
@interface MPMediaPropertyPredicate : MPMediaPredicate
+ (MPMediaPropertyPredicate *)predicateWithValue:(nullable id)value forProperty:(NSString *)property;
+ (MPMediaPropertyPredicate *)predicateWithValue:(nullable id)value forProperty:(NSString *)property comparisonType:(MPMediaPredicateComparison)comparisonType;
@property (nonatomic, readonly, copy) NSString *property;
@property (nonatomic, readonly, copy, nullable) id value;
@property (nonatomic, readonly) MPMediaPredicateComparison comparisonType;
@end
@interface MPMediaQuerySection : NSObject <NSSecureCoding, NSCopying>
@property (nonatomic, readonly, copy) NSString *title;
@property (nonatomic, readonly) NSRange range;
@end
@interface MPMediaQuery : NSObject <NSSecureCoding, NSCopying>
- (instancetype)initWithFilterPredicates:(nullable NSSet<MPMediaPredicate *> *)filterPredicates NS_DESIGNATED_INITIALIZER;
@property (nonatomic, strong, nullable) NSSet<MPMediaPredicate *> *filterPredicates;
- (void)addFilterPredicate:(MPMediaPredicate *)predicate;
- (void)removeFilterPredicate:(MPMediaPredicate *)predicate;
@property (nonatomic, readonly, nullable) NSArray<MPMediaItem *> *items;
@property (nonatomic, readonly, nullable) NSArray<MPMediaItemCollection *> *collections;
@property (nonatomic) MPMediaGrouping groupingType;
@property (nonatomic, readonly, nullable) NSArray<MPMediaQuerySection *> *itemSections API_AVAILABLE(ios(4.2));
@property (nonatomic, readonly, nullable) NSArray<MPMediaQuerySection *> *collectionSections API_AVAILABLE(ios(4.2));
+ (MPMediaQuery *)albumsQuery;
+ (MPMediaQuery *)artistsQuery;
+ (MPMediaQuery *)songsQuery;
+ (MPMediaQuery *)playlistsQuery;
+ (MPMediaQuery *)podcastsQuery;
+ (MPMediaQuery *)audiobooksQuery;
+ (MPMediaQuery *)compilationsQuery;
+ (MPMediaQuery *)composersQuery;
+ (MPMediaQuery *)genresQuery;
@end
NS_ASSUME_NONNULL_END
