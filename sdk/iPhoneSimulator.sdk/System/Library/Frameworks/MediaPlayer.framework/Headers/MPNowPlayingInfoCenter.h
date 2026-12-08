/* cerise: MPNowPlayingInfoCenter, which shows what the app is playing on
   the Lock Screen, in Control Center and in CarPlay. */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSUInteger, MPNowPlayingInfoMediaType) {
    MPNowPlayingInfoMediaTypeNone = 0,
    MPNowPlayingInfoMediaTypeAudio,
    MPNowPlayingInfoMediaTypeVideo,
} API_AVAILABLE(ios(10.0));
typedef NS_ENUM(NSUInteger, MPNowPlayingPlaybackState) {
    MPNowPlayingPlaybackStateUnknown = 0,
    MPNowPlayingPlaybackStatePlaying,
    MPNowPlayingPlaybackStatePaused,
    MPNowPlayingPlaybackStateStopped,
    MPNowPlayingPlaybackStateInterrupted,
} API_AVAILABLE(ios(13.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyElapsedPlaybackTime API_AVAILABLE(ios(5.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyPlaybackRate API_AVAILABLE(ios(5.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyDefaultPlaybackRate API_AVAILABLE(ios(8.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyPlaybackQueueIndex API_AVAILABLE(ios(5.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyPlaybackQueueCount API_AVAILABLE(ios(5.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyChapterNumber API_AVAILABLE(ios(5.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyChapterCount API_AVAILABLE(ios(5.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyIsLiveStream API_AVAILABLE(ios(10.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyAvailableLanguageOptions API_AVAILABLE(ios(9.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyCurrentLanguageOptions API_AVAILABLE(ios(9.0));
MP_EXTERN NSString *const MPNowPlayingInfoCollectionIdentifier API_AVAILABLE(ios(9.3));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyExternalContentIdentifier API_AVAILABLE(ios(10.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyExternalUserProfileIdentifier API_AVAILABLE(ios(10.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyServiceIdentifier API_AVAILABLE(ios(11.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyPlaybackProgress API_AVAILABLE(ios(10.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyMediaType API_AVAILABLE(ios(10.0));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyAssetURL API_AVAILABLE(ios(10.3));
MP_EXTERN NSString *const MPNowPlayingInfoPropertyCurrentPlaybackDate API_AVAILABLE(ios(11.1));
API_AVAILABLE(ios(5.0))
@interface MPNowPlayingInfoCenter : NSObject
@property (class, readonly) MPNowPlayingInfoCenter *defaultCenter;
@property (nonatomic, copy, nullable) NSDictionary<NSString *, id> *nowPlayingInfo;
@property (nonatomic) MPNowPlayingPlaybackState playbackState API_AVAILABLE(ios(13.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
