/* cerise: MPMediaPlayback, the playback controls movie and music players
 * share.
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpmediaplayback).
 */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MPMediaPlayback
- (void)prepareToPlay;
@property (nonatomic, readonly) BOOL isPreparedToPlay;
- (void)play;
- (void)pause;
- (void)stop;
@property (nonatomic) NSTimeInterval currentPlaybackTime;
@property (nonatomic) float currentPlaybackRate;
- (void)beginSeekingForward;
- (void)beginSeekingBackward;
- (void)endSeeking;
@end
MP_EXTERN NSString *const MPMediaPlaybackIsPreparedToPlayDidChangeNotification API_AVAILABLE(ios(3.2));
NS_ASSUME_NONNULL_END
