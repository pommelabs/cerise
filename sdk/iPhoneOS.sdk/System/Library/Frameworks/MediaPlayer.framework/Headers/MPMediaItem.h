/* cerise: the media item property keys that Now Playing information uses,
   and the repeat and shuffle modes. */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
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
NS_ASSUME_NONNULL_END
