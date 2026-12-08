/* cerise: AVRoutePickerView, from Apple's documentation. */
#import <UIKit/UIKit.h>
NS_ASSUME_NONNULL_BEGIN
@protocol AVRoutePickerViewDelegate;
API_AVAILABLE(ios(11.0))
@interface AVRoutePickerView : UIView
@property (nonatomic, weak, nullable) id<AVRoutePickerViewDelegate> delegate;
@property (nonatomic, strong, null_resettable) UIColor *activeTintColor;
@property (nonatomic) BOOL prioritizesVideoDevices API_AVAILABLE(ios(13.0));
@end
@protocol AVRoutePickerViewDelegate <NSObject>
@optional
- (void)routePickerViewWillBeginPresentingRoutes:(AVRoutePickerView *)routePickerView;
- (void)routePickerViewDidEndPresentingRoutes:(AVRoutePickerView *)routePickerView;
@end
NS_ASSUME_NONNULL_END
