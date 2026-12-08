/* cerise: UISlider. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIControl.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImageView, UIImage, UIColor, UISliderTick;
/* From Apple's public documentation of UISliderTick and
   UISliderTrackConfiguration (iOS 26). */
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(26.0))
@interface UISliderTrackConfiguration : NSObject <NSCopying, NSCoding>
+ (instancetype)configurationWithNumberOfTicks:(NSInteger)ticks;
+ (instancetype)configurationWithTicks:(NSArray<UISliderTick *> *)ticks;
@property (nonatomic) BOOL allowsTickValuesOnly;
@property (nonatomic) float neutralValue;
@property (nonatomic) float minimumEnabledValue;
@property (nonatomic) float maximumEnabledValue;
@property (nonatomic, copy, readonly) NSArray<UISliderTick *> *ticks;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(26.0))
@interface UISliderTick : NSObject <NSCopying, NSCoding>
+ (instancetype)tickWithPosition:(float)position title:(nullable NSString *)title image:(nullable UIImage *)image;
@property (nonatomic, readonly) float position;
@property (nonatomic, copy, nullable) NSString *title;
@property (nonatomic, copy, nullable) UIImage *image;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UISlider : UIControl <NSCoding>
@property (nonatomic) float value;
@property (nonatomic) float minimumValue;
@property (nonatomic) float maximumValue;
@property (nullable, nonatomic, strong) UIImage *minimumValueImage;
@property (nullable, nonatomic, strong) UIImage *maximumValueImage;
@property (nonatomic, getter=isContinuous) BOOL continuous;
@property (nullable, nonatomic, strong) UIColor *minimumTrackTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIColor *maximumTrackTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
@property (nullable, nonatomic, strong) UIColor *thumbTintColor UI_APPEARANCE_SELECTOR API_AVAILABLE(ios(5.0));
- (void)setValue:(float)value animated:(BOOL)animated;
- (void)setThumbImage:(nullable UIImage *)image forState:(UIControlState)state;
- (void)setMinimumTrackImage:(nullable UIImage *)image forState:(UIControlState)state;
- (void)setMaximumTrackImage:(nullable UIImage *)image forState:(UIControlState)state;
- (nullable UIImage *)thumbImageForState:(UIControlState)state;
- (nullable UIImage *)minimumTrackImageForState:(UIControlState)state;
- (nullable UIImage *)maximumTrackImageForState:(UIControlState)state;
@property (nullable, nonatomic, readonly) UIImage *currentThumbImage;
@property (nullable, nonatomic, readonly) UIImage *currentMinimumTrackImage;
@property (nullable, nonatomic, readonly) UIImage *currentMaximumTrackImage;
- (CGRect)minimumValueImageRectForBounds:(CGRect)bounds;
- (CGRect)maximumValueImageRectForBounds:(CGRect)bounds;
- (CGRect)trackRectForBounds:(CGRect)bounds;
- (CGRect)thumbRectForBounds:(CGRect)bounds trackRect:(CGRect)rect value:(float)value;
@property (nonatomic, copy, nullable) UISliderTrackConfiguration *trackConfiguration API_AVAILABLE(ios(26.0));
@end
NS_ASSUME_NONNULL_END
