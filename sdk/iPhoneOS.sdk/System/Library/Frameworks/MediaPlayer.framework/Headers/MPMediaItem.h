/* cerise: MPMediaItem, a song or other item in the device's media
   library, its property keys (which Now Playing information uses too), and
   the repeat and shuffle modes. */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
#import <MediaPlayer/MPMediaEntity.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, MPRepeatType) {
    MPRepeatTypeOff,
    MPRepeatTypeOne,
    MPRepeatTypeAll,
} API_AVAILABLE(ios(3.0));
typedef NS_ENUM(NSInteger, MPShuffleType) {
    MPShuffleTypeOff,
    MPShuffleTypeItems,
    MPShuffleTypeCollections,
} API_AVAILABLE(ios(3.0));
typedef NS_OPTIONS(NSUInteger, MPMediaType) {
    MPMediaTypeMusic = 1 << 0,
    MPMediaTypePodcast = 1 << 1,
    MPMediaTypeAudioBook = 1 << 2,
    MPMediaTypeAudioITunesU = 1 << 3,
    MPMediaTypeAnyAudio = 0x00ff,
    MPMediaTypeMovie = 1 << 8,
    MPMediaTypeTVShow = 1 << 9,
    MPMediaTypeVideoPodcast = 1 << 10,
    MPMediaTypeMusicVideo = 1 << 11,
    MPMediaTypeVideoITunesU = 1 << 12,
    MPMediaTypeHomeVideo = 1 << 13,
    MPMediaTypeAnyVideo = 0xff00,
    MPMediaTypeAny = ~0UL,
} API_AVAILABLE(ios(3.0));
MP_EXTERN NSString *const MPMediaItemPropertyPersistentID API_AVAILABLE(ios(4.2));
MP_EXTERN NSString *const MPMediaItemPropertyMediaType;
MP_EXTERN NSString *const MPMediaItemPropertyTitle;
MP_EXTERN NSString *const MPMediaItemPropertyAlbumTitle;
MP_EXTERN NSString *const MPMediaItemPropertyAlbumPersistentID API_AVAILABLE(ios(4.2));
MP_EXTERN NSString *const MPMediaItemPropertyArtist;
MP_EXTERN NSString *const MPMediaItemPropertyArtistPersistentID API_AVAILABLE(ios(4.2));
MP_EXTERN NSString *const MPMediaItemPropertyAlbumArtist;
MP_EXTERN NSString *const MPMediaItemPropertyGenre;
MP_EXTERN NSString *const MPMediaItemPropertyComposer;
MP_EXTERN NSString *const MPMediaItemPropertyPlaybackDuration;
MP_EXTERN NSString *const MPMediaItemPropertyAlbumTrackNumber;
MP_EXTERN NSString *const MPMediaItemPropertyAlbumTrackCount;
MP_EXTERN NSString *const MPMediaItemPropertyDiscNumber;
MP_EXTERN NSString *const MPMediaItemPropertyDiscCount;
MP_EXTERN NSString *const MPMediaItemPropertyArtwork;
MP_EXTERN NSString *const MPMediaItemPropertyIsExplicit API_AVAILABLE(ios(7.0));
MP_EXTERN NSString *const MPMediaItemPropertyLyrics;
MP_EXTERN NSString *const MPMediaItemPropertyReleaseDate API_AVAILABLE(ios(4.0));
MP_EXTERN NSString *const MPMediaItemPropertyAssetURL API_AVAILABLE(ios(4.0));
MP_EXTERN NSString *const MPMediaItemPropertyPodcastTitle;
@class MPMediaItemArtwork;
@interface MPMediaItem : MPMediaEntity
+ (NSString *)persistentIDPropertyForGroupingType:(NSInteger)groupingType API_AVAILABLE(ios(4.2));
+ (NSString *)titlePropertyForGroupingType:(NSInteger)groupingType API_AVAILABLE(ios(4.2));
@property (nonatomic, readonly, nullable) NSString *title API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) NSString *albumTitle API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) NSString *artist API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) NSString *albumArtist API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) NSString *genre API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) NSString *composer API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) NSTimeInterval playbackDuration API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) NSUInteger albumTrackNumber API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) MPMediaItemArtwork *artwork API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly, nullable) NSURL *assetURL API_AVAILABLE(ios(7.0));
@property (nonatomic, readonly) MPMediaType mediaType API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
