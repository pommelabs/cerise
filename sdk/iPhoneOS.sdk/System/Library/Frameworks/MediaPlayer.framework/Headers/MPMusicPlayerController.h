/* cerise: MPMusicPlayerController, which plays items from the device's
 * media library, either in the app or in the system's music player.
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpmusicplayercontroller).
 */
#import <MediaPlayer/MPMediaPlayback.h>
#import <MediaPlayer/MPMediaQuery.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, MPMusicPlaybackState) {
	MPMusicPlaybackStateStopped,
	MPMusicPlaybackStatePlaying,
	MPMusicPlaybackStatePaused,
	MPMusicPlaybackStateInterrupted,
	MPMusicPlaybackStateSeekingForward,
	MPMusicPlaybackStateSeekingBackward,
};
typedef NS_ENUM(NSInteger, MPMusicRepeatMode) {
	MPMusicRepeatModeDefault,
	MPMusicRepeatModeNone,
	MPMusicRepeatModeOne,
	MPMusicRepeatModeAll,
};
typedef NS_ENUM(NSInteger, MPMusicShuffleMode) {
	MPMusicShuffleModeDefault,
	MPMusicShuffleModeOff,
	MPMusicShuffleModeSongs,
	MPMusicShuffleModeAlbums,
};
@interface MPMusicPlayerController : NSObject <MPMediaPlayback>
@property (class, nonatomic, readonly) MPMusicPlayerController *applicationMusicPlayer;
@property (class, nonatomic, readonly) MPMusicPlayerController *systemMusicPlayer API_AVAILABLE(ios(8.0));
@property (class, nonatomic, readonly) MPMusicPlayerController *iPodMusicPlayer API_DEPRECATED_WITH_REPLACEMENT("systemMusicPlayer", ios(3.0, 8.0));
@property (nonatomic, readonly) MPMusicPlaybackState playbackState;
@property (nonatomic) MPMusicRepeatMode repeatMode;
@property (nonatomic) MPMusicShuffleMode shuffleMode;
@property (nonatomic) float volume API_DEPRECATED("Use MPVolumeView.", ios(3.0, 7.0));
@property (nonatomic, copy, nullable) MPMediaItem *nowPlayingItem;
@property (nonatomic, readonly) NSUInteger indexOfNowPlayingItem API_AVAILABLE(ios(5.0));
- (void)setQueueWithQuery:(MPMediaQuery *)query;
- (void)setQueueWithItemCollection:(MPMediaItemCollection *)itemCollection;
- (void)skipToNextItem;
- (void)skipToBeginning;
- (void)skipToPreviousItem;
- (void)beginGeneratingPlaybackNotifications;
- (void)endGeneratingPlaybackNotifications;
@end
MP_EXTERN NSString *const MPMusicPlayerControllerPlaybackStateDidChangeNotification;
MP_EXTERN NSString *const MPMusicPlayerControllerNowPlayingItemDidChangeNotification;
MP_EXTERN NSString *const MPMusicPlayerControllerVolumeDidChangeNotification;
NS_ASSUME_NONNULL_END
