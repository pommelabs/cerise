/* cerise: MPMoviePlayerController, iPhone OS's movie player (deprecated
 * in iOS 9 for AVKit's AVPlayerViewController), its modes and states, and
 * its notifications.
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpmovieplayercontroller).
 */
#import <UIKit/UIKit.h>
#import <MediaPlayer/MPMediaPlayback.h>
NS_ASSUME_NONNULL_BEGIN
#define CERISE_MP_MOVIE_DEPRECATED(from) API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(from, 9.0))
typedef NS_ENUM(NSInteger, MPMovieScalingMode) {
	MPMovieScalingModeNone,
	MPMovieScalingModeAspectFit,
	MPMovieScalingModeAspectFill,
	MPMovieScalingModeFill,
} CERISE_MP_MOVIE_DEPRECATED(2.0);
typedef NS_ENUM(NSInteger, MPMoviePlaybackState) {
	MPMoviePlaybackStateStopped,
	MPMoviePlaybackStatePlaying,
	MPMoviePlaybackStatePaused,
	MPMoviePlaybackStateInterrupted,
	MPMoviePlaybackStateSeekingForward,
	MPMoviePlaybackStateSeekingBackward,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_OPTIONS(NSUInteger, MPMovieLoadState) {
	MPMovieLoadStateUnknown = 0,
	MPMovieLoadStatePlayable = 1 << 0,
	MPMovieLoadStatePlaythroughOK = 1 << 1,
	MPMovieLoadStateStalled = 1 << 2,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_ENUM(NSInteger, MPMovieRepeatMode) {
	MPMovieRepeatModeNone,
	MPMovieRepeatModeOne,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_ENUM(NSInteger, MPMovieControlStyle) {
	MPMovieControlStyleNone,
	MPMovieControlStyleEmbedded,
	MPMovieControlStyleFullscreen,
	MPMovieControlStyleDefault = MPMovieControlStyleFullscreen,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_ENUM(NSInteger, MPMovieFinishReason) {
	MPMovieFinishReasonPlaybackEnded,
	MPMovieFinishReasonPlaybackError,
	MPMovieFinishReasonUserExited,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_OPTIONS(NSUInteger, MPMovieMediaTypeMask) {
	MPMovieMediaTypeMaskNone = 0,
	MPMovieMediaTypeMaskVideo = 1 << 0,
	MPMovieMediaTypeMaskAudio = 1 << 1,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_ENUM(NSInteger, MPMovieSourceType) {
	MPMovieSourceTypeUnknown,
	MPMovieSourceTypeFile,
	MPMovieSourceTypeStreaming,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_ENUM(NSInteger, MPMovieTimeOption) {
	MPMovieTimeOptionNearestKeyFrame,
	MPMovieTimeOptionExact,
} CERISE_MP_MOVIE_DEPRECATED(3.2);
typedef NS_ENUM(NSInteger, MPMovieControlMode) {
	MPMovieControlModeDefault,
	MPMovieControlModeVolumeOnly,
	MPMovieControlModeHidden,
} API_DEPRECATED("Use MPMovieControlStyle.", ios(2.0, 3.2));
CERISE_MP_MOVIE_DEPRECATED(2.0)
@interface MPMoviePlayerController : NSObject <MPMediaPlayback>
- (nullable instancetype)initWithContentURL:(nullable NSURL *)url NS_DESIGNATED_INITIALIZER;
@property (nonatomic, copy, nullable) NSURL *contentURL;
@property (nonatomic, readonly) UIView *view API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic, readonly) UIView *backgroundView API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic, readonly) MPMoviePlaybackState playbackState API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic, readonly) MPMovieLoadState loadState API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic) MPMovieControlStyle controlStyle API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic) MPMovieRepeatMode repeatMode API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic) BOOL shouldAutoplay API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic, getter=isFullscreen) BOOL fullscreen API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
- (void)setFullscreen:(BOOL)fullscreen animated:(BOOL)animated API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic) MPMovieScalingMode scalingMode;
@property (nonatomic, readonly) BOOL readyForDisplay API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(6.0, 9.0));
@property (nonatomic, readonly) MPMovieMediaTypeMask movieMediaTypes API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic) MPMovieSourceType movieSourceType API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic, readonly) NSTimeInterval duration API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic, readonly) NSTimeInterval playableDuration API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic, readonly) CGSize naturalSize API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic) NSTimeInterval initialPlaybackTime;
@property (nonatomic) NSTimeInterval endPlaybackTime API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@property (nonatomic) BOOL allowsAirPlay API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(4.3, 9.0));
- (nullable UIImage *)thumbnailImageAtTime:(NSTimeInterval)playbackTime timeOption:(MPMovieTimeOption)option API_DEPRECATED("Use AVAssetImageGenerator.", ios(3.2, 7.0));
@property (nonatomic) MPMovieControlMode movieControlMode API_DEPRECATED("Use controlStyle.", ios(2.0, 3.2));
@property (nonatomic, retain, nullable) UIColor *backgroundColor API_DEPRECATED("Use backgroundView.", ios(2.0, 3.2));
@end
MP_EXTERN NSString *const MPMoviePlayerPlaybackDidFinishNotification CERISE_MP_MOVIE_DEPRECATED(2.0);
MP_EXTERN NSString *const MPMoviePlayerPlaybackDidFinishReasonUserInfoKey CERISE_MP_MOVIE_DEPRECATED(3.2);
MP_EXTERN NSString *const MPMoviePlayerScalingModeDidChangeNotification CERISE_MP_MOVIE_DEPRECATED(2.0);
MP_EXTERN NSString *const MPMoviePlayerContentPreloadDidFinishNotification API_DEPRECATED("Use MPMoviePlayerLoadStateDidChangeNotification.", ios(2.0, 3.2));
MP_EXTERN NSString *const MPMoviePlayerPlaybackStateDidChangeNotification CERISE_MP_MOVIE_DEPRECATED(3.2);
MP_EXTERN NSString *const MPMoviePlayerLoadStateDidChangeNotification CERISE_MP_MOVIE_DEPRECATED(3.2);
MP_EXTERN NSString *const MPMoviePlayerNowPlayingMovieDidChangeNotification CERISE_MP_MOVIE_DEPRECATED(3.2);
MP_EXTERN NSString *const MPMoviePlayerWillEnterFullscreenNotification CERISE_MP_MOVIE_DEPRECATED(3.2);
MP_EXTERN NSString *const MPMoviePlayerDidEnterFullscreenNotification CERISE_MP_MOVIE_DEPRECATED(3.2);
MP_EXTERN NSString *const MPMoviePlayerWillExitFullscreenNotification CERISE_MP_MOVIE_DEPRECATED(3.2);
MP_EXTERN NSString *const MPMoviePlayerDidExitFullscreenNotification CERISE_MP_MOVIE_DEPRECATED(3.2);
CERISE_MP_MOVIE_DEPRECATED(3.2)
@interface MPMoviePlayerViewController : UIViewController
- (nullable instancetype)initWithContentURL:(nullable NSURL *)contentURL NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly, nullable) MPMoviePlayerController *moviePlayer;
@end
@interface UIViewController (MPMoviePlayerViewController)
- (void)presentMoviePlayerViewControllerAnimated:(MPMoviePlayerViewController *)moviePlayerViewController API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
- (void)dismissMoviePlayerViewControllerAnimated API_DEPRECATED("Use AVPlayerViewController in AVKit.", ios(3.2, 9.0));
@end
#undef CERISE_MP_MOVIE_DEPRECATED
NS_ASSUME_NONNULL_END
