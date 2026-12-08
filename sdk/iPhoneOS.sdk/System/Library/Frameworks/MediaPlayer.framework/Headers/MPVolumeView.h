/* cerise: MPVolumeView, the system volume slider and route button. */
#import <UIKit/UIKit.h>
#import <MediaPlayer/MediaPlayerDefines.h>
NS_ASSUME_NONNULL_BEGIN
MP_EXTERN NSString *const MPVolumeViewWirelessRoutesAvailableDidChangeNotification API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
MP_EXTERN NSString *const MPVolumeViewWirelessRouteActiveDidChangeNotification API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
API_AVAILABLE(ios(2.0))
@interface MPVolumeView : UIView <NSCoding>
@property (nonatomic) BOOL showsVolumeSlider API_AVAILABLE(ios(4.2));
@property (nonatomic) BOOL showsRouteButton API_DEPRECATED("Use AVRoutePickerView", ios(4.2, 13.0));
@property (nonatomic, readonly) BOOL areWirelessRoutesAvailable API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
@property (nonatomic, readonly) BOOL isWirelessRouteActive API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
- (void)setMinimumVolumeSliderImage:(nullable UIImage *)image forState:(UIControlState)state API_AVAILABLE(ios(6.0));
- (void)setMaximumVolumeSliderImage:(nullable UIImage *)image forState:(UIControlState)state API_AVAILABLE(ios(6.0));
- (void)setVolumeThumbImage:(nullable UIImage *)image forState:(UIControlState)state API_AVAILABLE(ios(6.0));
- (nullable UIImage *)minimumVolumeSliderImageForState:(UIControlState)state API_AVAILABLE(ios(6.0));
- (nullable UIImage *)maximumVolumeSliderImageForState:(UIControlState)state API_AVAILABLE(ios(6.0));
- (nullable UIImage *)volumeThumbImageForState:(UIControlState)state API_AVAILABLE(ios(6.0));
- (CGRect)volumeSliderRectForBounds:(CGRect)bounds API_AVAILABLE(ios(6.0));
- (CGRect)volumeThumbRectForBounds:(CGRect)bounds volumeSliderRect:(CGRect)rect value:(float)value API_AVAILABLE(ios(6.0));
- (void)setRouteButtonImage:(nullable UIImage *)image forState:(UIControlState)state API_DEPRECATED("Use AVRoutePickerView", ios(6.0, 13.0));
- (nullable UIImage *)routeButtonImageForState:(UIControlState)state API_DEPRECATED("Use AVRoutePickerView", ios(6.0, 13.0));
- (CGRect)routeButtonRectForBounds:(CGRect)bounds API_DEPRECATED("Use AVRoutePickerView", ios(6.0, 13.0));
@property (nonatomic, strong, nullable) UIImage *volumeWarningSliderImage API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
