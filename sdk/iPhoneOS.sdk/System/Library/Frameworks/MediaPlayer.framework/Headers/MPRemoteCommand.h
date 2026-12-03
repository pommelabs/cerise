/* cerise: MPRemoteCommand and its subclasses, the playback commands that
   headphones, the Lock Screen and CarPlay send. */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
#import <MediaPlayer/MPMediaItem.h>
#import <MediaPlayer/MPRemoteCommandEvent.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, MPRemoteCommandHandlerStatus) {
    MPRemoteCommandHandlerStatusSuccess = 0,
    MPRemoteCommandHandlerStatusNoSuchContent = 100,
    MPRemoteCommandHandlerStatusNoActionableNowPlayingItem API_AVAILABLE(ios(9.1)) = 110,
    MPRemoteCommandHandlerStatusDeviceNotFound API_AVAILABLE(ios(11.0)) = 120,
    MPRemoteCommandHandlerStatusCommandFailed = 200,
} API_AVAILABLE(ios(9.0));
API_AVAILABLE(ios(7.1))
@interface MPRemoteCommand : NSObject
@property (nonatomic, assign, getter=isEnabled) BOOL enabled;
- (void)addTarget:(id)target action:(SEL)action;
- (void)removeTarget:(id)target action:(nullable SEL)action;
- (void)removeTarget:(nullable id)target;
- (id)addTargetWithHandler:(MPRemoteCommandHandlerStatus (^)(MPRemoteCommandEvent *event))handler;
@end
API_AVAILABLE(ios(7.1))
@interface MPSkipIntervalCommand : MPRemoteCommand
@property (nonatomic, copy) NSArray<NSNumber *> *preferredIntervals;
@end
API_AVAILABLE(ios(7.1))
@interface MPFeedbackCommand : MPRemoteCommand
@property (nonatomic, assign, getter=isActive) BOOL active;
@property (nonatomic, copy) NSString *localizedTitle;
@property (nonatomic, copy) NSString *localizedShortTitle API_AVAILABLE(ios(8.0));
@end
API_AVAILABLE(ios(7.1))
@interface MPRatingCommand : MPRemoteCommand
@property (nonatomic, assign) float minimumRating;
@property (nonatomic, assign) float maximumRating;
@end
API_AVAILABLE(ios(7.1))
@interface MPChangePlaybackRateCommand : MPRemoteCommand
@property (nonatomic, copy) NSArray<NSNumber *> *supportedPlaybackRates;
@end
API_AVAILABLE(ios(9.1))
@interface MPChangePlaybackPositionCommand : MPRemoteCommand
@end
API_AVAILABLE(ios(8.0))
@interface MPChangeShuffleModeCommand : MPRemoteCommand
@property (nonatomic, assign) MPShuffleType currentShuffleType;
@end
API_AVAILABLE(ios(8.0))
@interface MPChangeRepeatModeCommand : MPRemoteCommand
@property (nonatomic, assign) MPRepeatType currentRepeatType;
@end
NS_ASSUME_NONNULL_END
