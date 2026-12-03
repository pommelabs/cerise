/* cerise: MPVolumeView, the system volume slider and route button. */
#import <UIKit/UIKit.h>
#import <MediaPlayer/MediaPlayerDefines.h>
NS_ASSUME_NONNULL_BEGIN
MP_EXTERN NSString *const MPVolumeViewWirelessRoutesAvailableDidChangeNotification API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
MP_EXTERN NSString *const MPVolumeViewWirelessRouteActiveDidChangeNotification API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
API_AVAILABLE(ios(2.0))
@interface MPVolumeView : UIView <NSCoding>
@property (nonatomic) BOOL showsVolumeSlider;
@property (nonatomic) BOOL showsRouteButton API_DEPRECATED("Use AVRoutePickerView", ios(4.2, 13.0));
@property (nonatomic, readonly) BOOL areWirelessRoutesAvailable API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
@property (nonatomic, readonly) BOOL isWirelessRouteActive API_DEPRECATED("Use AVRouteDetector", ios(7.0, 13.0));
- (void)setMinimumVolumeSliderImage:(nullable UIImage *)image forState:(UIControlState)state;
- (void)setMaximumVolumeSliderImage:(nullable UIImage *)image forState:(UIControlState)state;
- (void)setVolumeThumbImage:(nullable UIImage *)image forState:(UIControlState)state;
- (nullable UIImage *)minimumVolumeSliderImageForState:(UIControlState)state;
- (nullable UIImage *)maximumVolumeSliderImageForState:(UIControlState)state;
- (nullable UIImage *)volumeThumbImageForState:(UIControlState)state;
- (CGRect)volumeSliderRectForBounds:(CGRect)bounds;
- (CGRect)volumeThumbRectForBounds:(CGRect)bounds volumeSliderRect:(CGRect)rect value:(float)value;
- (void)setRouteButtonImage:(nullable UIImage *)image forState:(UIControlState)state API_DEPRECATED("Use AVRoutePickerView", ios(6.0, 13.0));
- (nullable UIImage *)routeButtonImageForState:(UIControlState)state API_DEPRECATED("Use AVRoutePickerView", ios(6.0, 13.0));
- (CGRect)routeButtonRectForBounds:(CGRect)bounds API_DEPRECATED("Use AVRoutePickerView", ios(6.0, 13.0));
@property (nonatomic, strong, nullable) UIImage *volumeWarningSliderImage API_AVAILABLE(ios(7.0));
@end
NS_ASSUME_NONNULL_END
