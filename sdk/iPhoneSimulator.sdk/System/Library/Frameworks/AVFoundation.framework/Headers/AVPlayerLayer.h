/* cerise: AVPlayerLayer, a layer that shows a player's video (Apple's
   AVPlayerLayer documentation). */
#import <QuartzCore/QuartzCore.h>
#import <AVFoundation/AVAnimation.h>
#import <AVFoundation/AVPlayer.h>

NS_ASSUME_NONNULL_BEGIN


API_AVAILABLE(ios(4.0))
@interface AVPlayerLayer : CALayer
+ (AVPlayerLayer *)playerLayerWithPlayer:(nullable AVPlayer *)player;
@property (nonatomic, retain, nullable) AVPlayer *player;
@property (copy) AVLayerVideoGravity videoGravity;
@property (nonatomic, readonly, getter=isReadyForDisplay) BOOL readyForDisplay;
@property (nonatomic, readonly) CGRect videoRect API_AVAILABLE(ios(7.0));
@end

NS_ASSUME_NONNULL_END
