/* cerise: UIToolbar. */
#import <Foundation/Foundation.h>
#import <UIKit/UIView.h>
#import <UIKit/UIInterface.h>
#import <UIKit/UIBarCommon.h>
#import <UIKit/UIBarButtonItem.h>
#import <UIKit/UIToolbarAppearance.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UIToolbarDelegate;
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIToolbar : UIView <UIBarPositioning>
@property (nonatomic) UIBarStyle barStyle;
@property (nullable, nonatomic, copy) NSArray<UIBarButtonItem *> *items;
@property (nonatomic, assign, getter=isTranslucent) BOOL translucent;
- (void)setItems:(nullable NSArray<UIBarButtonItem *> *)items animated:(BOOL)animated;
@property (null_resettable, nonatomic, strong) UIColor *tintColor;
@property (nullable, nonatomic, strong) UIColor *barTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(7.0));
@property (nonatomic, readwrite, copy) UIToolbarAppearance *standardAppearance UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, copy, nullable) UIToolbarAppearance *compactAppearance UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(13.0));
@property (nonatomic, readwrite, copy, nullable) UIToolbarAppearance *scrollEdgeAppearance UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(15.0));
@property (nonatomic, readwrite, copy, nullable) UIToolbarAppearance *compactScrollEdgeAppearance UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(15.0));
@property (nullable, nonatomic, weak) id<UIToolbarDelegate> delegate API_AVAILABLE(ios(7.0));
- (void)setBackgroundImage:(nullable UIImage *)backgroundImage forToolbarPosition:(UIBarPosition)topOrBottom barMetrics:(UIBarMetrics)barMetrics UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
- (nullable UIImage *)backgroundImageForToolbarPosition:(UIBarPosition)topOrBottom barMetrics:(UIBarMetrics)barMetrics UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
- (void)setShadowImage:(nullable UIImage *)shadowImage forToolbarPosition:(UIBarPosition)topOrBottom UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(6.0));
- (nullable UIImage *)shadowImageForToolbarPosition:(UIBarPosition)topOrBottom UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(6.0));
@end
NS_SWIFT_UI_ACTOR
@protocol UIToolbarDelegate <UIBarPositioningDelegate>
@end
NS_ASSUME_NONNULL_END
