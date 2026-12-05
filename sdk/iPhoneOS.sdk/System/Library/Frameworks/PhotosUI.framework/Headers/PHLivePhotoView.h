/* cerise: PHLivePhotoView, which shows a live photo and plays its motion
   when touched. Written from Apple's PhotosUI documentation. */
#import <UIKit/UIKit.h>
#import <Photos/Photos.h>
#import <PhotosUI/PhotosUIDefines.h>
NS_ASSUME_NONNULL_BEGIN
@protocol PHLivePhotoViewDelegate;
typedef NS_ENUM(NSInteger, PHLivePhotoViewPlaybackStyle) {
    PHLivePhotoViewPlaybackStyleUndefined = 0,
    PHLivePhotoViewPlaybackStyleFull,
    PHLivePhotoViewPlaybackStyleHint,
} API_AVAILABLE(ios(9.1));
API_AVAILABLE(ios(9.1)) NS_SWIFT_UI_ACTOR
@interface PHLivePhotoView : UIView
@property (readwrite, nonatomic, weak, nullable) id<PHLivePhotoViewDelegate> delegate;
@property (readwrite, nonatomic, strong, nullable) PHLivePhoto *livePhoto;
@property (readwrite, nonatomic, assign, getter=isMuted) BOOL muted;
@property (readonly, nonatomic, strong) UIGestureRecognizer *playbackGestureRecognizer;
- (void)startPlaybackWithStyle:(PHLivePhotoViewPlaybackStyle)playbackStyle;
- (void)stopPlayback;
- (void)stopPlaybackAnimated:(BOOL)animated API_AVAILABLE(ios(16.0));
@end
API_AVAILABLE(ios(9.1)) NS_SWIFT_UI_ACTOR
@protocol PHLivePhotoViewDelegate <NSObject>
@optional
- (BOOL)livePhotoView:(PHLivePhotoView *)livePhotoView canBeginPlaybackWithStyle:(PHLivePhotoViewPlaybackStyle)playbackStyle;
- (void)livePhotoView:(PHLivePhotoView *)livePhotoView willBeginPlaybackWithStyle:(PHLivePhotoViewPlaybackStyle)playbackStyle;
- (void)livePhotoView:(PHLivePhotoView *)livePhotoView didEndPlaybackWithStyle:(PHLivePhotoViewPlaybackStyle)playbackStyle;
@end
NS_ASSUME_NONNULL_END
