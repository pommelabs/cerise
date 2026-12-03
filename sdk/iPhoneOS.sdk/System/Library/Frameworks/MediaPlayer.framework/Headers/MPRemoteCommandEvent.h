/* cerise: MPRemoteCommandEvent and its subclasses, which carry the details
   of a remote command (seek position, rate, interval and so on). */
#import <Foundation/Foundation.h>
#import <MediaPlayer/MediaPlayerDefines.h>
#import <MediaPlayer/MPMediaItem.h>
NS_ASSUME_NONNULL_BEGIN
@class MPRemoteCommand, MPNowPlayingInfoLanguageOption;
API_AVAILABLE(ios(7.1))
@interface MPRemoteCommandEvent : NSObject
@property (nonatomic, readonly) MPRemoteCommand *command;
@property (nonatomic, readonly) NSTimeInterval timestamp;
@end
API_AVAILABLE(ios(7.1))
@interface MPSkipIntervalCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) NSTimeInterval interval;
@end
typedef NS_ENUM(NSUInteger, MPSeekCommandEventType) {
    MPSeekCommandEventTypeBeginSeeking,
    MPSeekCommandEventTypeEndSeeking,
} API_AVAILABLE(ios(7.1));
API_AVAILABLE(ios(7.1))
@interface MPSeekCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) MPSeekCommandEventType type;
@end
API_AVAILABLE(ios(7.1))
@interface MPRatingCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) float rating;
@end
API_AVAILABLE(ios(7.1))
@interface MPChangePlaybackRateCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) float playbackRate;
@end
API_AVAILABLE(ios(7.1))
@interface MPFeedbackCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly, getter=isNegative) BOOL negative;
@end
typedef NS_ENUM(NSInteger, MPChangeLanguageOptionSetting) {
    MPChangeLanguageOptionSettingNone,
    MPChangeLanguageOptionSettingNowPlayingItemOnly,
    MPChangeLanguageOptionSettingPermanent,
} API_AVAILABLE(ios(9.3));
API_AVAILABLE(ios(9.0))
@interface MPChangeLanguageOptionCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) MPNowPlayingInfoLanguageOption *languageOption;
@property (nonatomic, readonly) MPChangeLanguageOptionSetting setting API_AVAILABLE(ios(9.3));
@end
API_AVAILABLE(ios(9.0))
@interface MPChangePlaybackPositionCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) NSTimeInterval positionTime;
@end
API_AVAILABLE(ios(8.0))
@interface MPChangeShuffleModeCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) MPShuffleType shuffleType;
@property (nonatomic, readonly) BOOL preservesShuffleMode API_AVAILABLE(ios(11.0));
@end
API_AVAILABLE(ios(8.0))
@interface MPChangeRepeatModeCommandEvent : MPRemoteCommandEvent
@property (nonatomic, readonly) MPRepeatType repeatType;
@property (nonatomic, readonly) BOOL preservesRepeatMode API_AVAILABLE(ios(11.0));
@end
NS_ASSUME_NONNULL_END
