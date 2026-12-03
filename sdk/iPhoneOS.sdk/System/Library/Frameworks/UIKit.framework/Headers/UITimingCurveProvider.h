/* cerise: UITimingCurveProvider. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIView.h>
NS_ASSUME_NONNULL_BEGIN
@class UICubicTimingParameters, UISpringTimingParameters;
typedef NS_ENUM(NSInteger, UITimingCurveType) {
    UITimingCurveTypeBuiltin = 0,
    UITimingCurveTypeCubic = 1,
    UITimingCurveTypeSpring = 2,
    UITimingCurveTypeComposed = 3,
};
NS_SWIFT_UI_ACTOR
@protocol UITimingCurveProvider <NSCoding, NSCopying>
@property (nonatomic, readonly) UITimingCurveType timingCurveType;
@property (nullable, nonatomic, readonly) UICubicTimingParameters *cubicTimingParameters;
@property (nullable, nonatomic, readonly) UISpringTimingParameters *springTimingParameters;
@end
NS_ASSUME_NONNULL_END
