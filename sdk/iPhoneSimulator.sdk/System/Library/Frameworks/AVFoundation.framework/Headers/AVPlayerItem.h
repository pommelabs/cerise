/* cerise: AVPlayerItem, the timing and presentation state of an asset that
   a player plays (Apple's AVPlayerItem documentation). */
#import <Foundation/Foundation.h>
#import <CoreMedia/CMTime.h>
#import <AVFoundation/AVAsset.h>

NS_ASSUME_NONNULL_BEGIN

typedef NS_ENUM(NSInteger, AVPlayerItemStatus) {
    AVPlayerItemStatusUnknown,
    AVPlayerItemStatusReadyToPlay,
    AVPlayerItemStatusFailed,
};

FOUNDATION_EXPORT NSNotificationName const AVPlayerItemTimeJumpedNotification API_AVAILABLE(ios(5.0));
FOUNDATION_EXPORT NSNotificationName const AVPlayerItemDidPlayToEndTimeNotification API_AVAILABLE(ios(4.0));
FOUNDATION_EXPORT NSNotificationName const AVPlayerItemFailedToPlayToEndTimeNotification API_AVAILABLE(ios(4.3));
FOUNDATION_EXPORT NSNotificationName const AVPlayerItemPlaybackStalledNotification API_AVAILABLE(ios(6.0));
FOUNDATION_EXPORT NSString *const AVPlayerItemFailedToPlayToEndTimeErrorKey API_AVAILABLE(ios(4.3));

API_AVAILABLE(ios(4.0))
@interface AVPlayerItem : NSObject <NSCopying>
+ (instancetype)playerItemWithURL:(NSURL *)URL;
+ (instancetype)playerItemWithAsset:(AVAsset *)asset;
- (instancetype)initWithURL:(NSURL *)URL;
- (instancetype)initWithAsset:(AVAsset *)asset;
@property (nonatomic, readonly) AVPlayerItemStatus status;
@property (nonatomic, readonly, nullable) NSError *error;
@property (nonatomic, readonly) AVAsset *asset;
@property (nonatomic, readonly) CMTime duration API_AVAILABLE(ios(4.3));
@property (nonatomic, readonly) CGSize presentationSize;
- (CMTime)currentTime;
- (void)seekToTime:(CMTime)time completionHandler:(void (^_Nullable)(BOOL finished))completionHandler API_AVAILABLE(ios(5.0));
@property (nonatomic) NSTimeInterval preferredForwardBufferDuration API_AVAILABLE(ios(10.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end

NS_ASSUME_NONNULL_END
