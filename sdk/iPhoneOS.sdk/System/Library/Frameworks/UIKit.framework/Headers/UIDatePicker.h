/* cerise: UIDatePicker, a control for picking a date, a time or both. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIControl.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, UIDatePickerMode) {
    UIDatePickerModeTime,
    UIDatePickerModeDate,
    UIDatePickerModeDateAndTime,
    UIDatePickerModeCountDownTimer,
    UIDatePickerModeYearAndMonth API_AVAILABLE(ios(17.4)),
};
typedef NS_ENUM(NSInteger, UIDatePickerStyle) {
    UIDatePickerStyleAutomatic,
    UIDatePickerStyleWheels,
    UIDatePickerStyleCompact,
    UIDatePickerStyleInline API_AVAILABLE(ios(14.0)),
} API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIDatePicker : UIControl <NSCoding>
@property (nonatomic) UIDatePickerMode datePickerMode;
@property (nullable, nonatomic, strong) NSLocale *locale;
@property (null_resettable, nonatomic, copy) NSCalendar *calendar;
@property (nullable, nonatomic, strong) NSTimeZone *timeZone;
@property (nonatomic, strong) NSDate *date;
@property (nullable, nonatomic, strong) NSDate *minimumDate;
@property (nullable, nonatomic, strong) NSDate *maximumDate;
@property (nonatomic) NSTimeInterval countDownDuration;
@property (nonatomic) NSInteger minuteInterval;
- (void)setDate:(NSDate *)date animated:(BOOL)animated;
@property (nonatomic) UIDatePickerStyle preferredDatePickerStyle API_AVAILABLE(ios(13.4));
@property (nonatomic, readonly) UIDatePickerStyle datePickerStyle API_AVAILABLE(ios(13.4));
@property (nonatomic) BOOL roundsToMinuteInterval API_AVAILABLE(ios(15.0));
@end
NS_ASSUME_NONNULL_END
