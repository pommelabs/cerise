/* cerise: INMediaItem, a song, album, video or other playable item, and
   the kinds of item SiriKit distinguishes. */
#import <Intents/IntentsDefines.h>
#import <Intents/INImage.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, INMediaItemType) {
    INMediaItemTypeUnknown = 0,
    INMediaItemTypeSong,
    INMediaItemTypeAlbum,
    INMediaItemTypeArtist,
    INMediaItemTypeGenre,
    INMediaItemTypePlaylist,
    INMediaItemTypePodcastShow,
    INMediaItemTypePodcastEpisode,
    INMediaItemTypePodcastPlaylist,
    INMediaItemTypeMusicStation,
    INMediaItemTypeAudioBook,
    INMediaItemTypeMovie,
    INMediaItemTypeTVShow,
    INMediaItemTypeTVShowEpisode,
    INMediaItemTypeMusicVideo,
    INMediaItemTypePodcastStation API_AVAILABLE(ios(13.0)),
    INMediaItemTypeRadioStation API_AVAILABLE(ios(13.0)),
    INMediaItemTypeStation API_AVAILABLE(ios(13.0)),
    INMediaItemTypeMusic API_AVAILABLE(ios(13.0)),
    INMediaItemTypeAlgorithmicRadioStation API_AVAILABLE(ios(13.0)),
    INMediaItemTypeNews API_AVAILABLE(ios(13.0)),
} API_AVAILABLE(ios(12.0));
INTENTS_EXTERN API_AVAILABLE(ios(12.0))
@interface INMediaItem : NSObject <NSCopying, NSSecureCoding>
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithIdentifier:(nullable NSString *)identifier
                             title:(nullable NSString *)title
                              type:(INMediaItemType)type
                           artwork:(nullable INImage *)artwork
                            artist:(nullable NSString *)artist NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(13.0));
- (instancetype)initWithIdentifier:(nullable NSString *)identifier
                             title:(nullable NSString *)title
                              type:(INMediaItemType)type
                           artwork:(nullable INImage *)artwork;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *identifier;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *title;
@property (readonly, assign, NS_NONATOMIC_IOSONLY) INMediaItemType type;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) INImage *artwork;
@property (readonly, copy, nullable, NS_NONATOMIC_IOSONLY) NSString *artist API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
