/* cerise: UIStringDrawing. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/NSStringDrawing.h>
NS_ASSUME_NONNULL_BEGIN
@class UIFont;
/* The line break and alignment types UIKit used before iOS 6 moved text
   layout to NSLineBreakMode and NSTextAlignment. Their values match. */
typedef NS_ENUM(NSInteger, UILineBreakMode) {
    UILineBreakModeWordWrap = 0,
    UILineBreakModeCharacterWrap,
    UILineBreakModeClip,
    UILineBreakModeHeadTruncation,
    UILineBreakModeTailTruncation,
    UILineBreakModeMiddleTruncation,
} API_DEPRECATED_WITH_REPLACEMENT("NSLineBreakMode", ios(2.0, 6.0));
typedef NS_ENUM(NSInteger, UITextAlignment) {
    UITextAlignmentLeft = 0,
    UITextAlignmentCenter,
    UITextAlignmentRight,
} API_DEPRECATED_WITH_REPLACEMENT("NSTextAlignment", ios(2.0, 6.0));
typedef NS_ENUM(NSInteger, UIBaselineAdjustment) {
    UIBaselineAdjustmentAlignBaselines = 0,
    UIBaselineAdjustmentAlignCenters = 1,
    UIBaselineAdjustmentNone = 2,
};
/* The text attribute keys bars and buttons took before NSAttributedString
   keys replaced them. */
UIKIT_EXTERN NSString *const UITextAttributeFont API_DEPRECATED_WITH_REPLACEMENT("NSFontAttributeName", ios(5.0, 7.0));
UIKIT_EXTERN NSString *const UITextAttributeTextColor API_DEPRECATED_WITH_REPLACEMENT("NSForegroundColorAttributeName", ios(5.0, 7.0));
UIKIT_EXTERN NSString *const UITextAttributeTextShadowColor API_DEPRECATED_WITH_REPLACEMENT("NSShadowAttributeName", ios(5.0, 7.0));
UIKIT_EXTERN NSString *const UITextAttributeTextShadowOffset API_DEPRECATED_WITH_REPLACEMENT("NSShadowAttributeName", ios(5.0, 7.0));
/* Measuring and drawing a string in one font, before NSAttributedString's
   attribute dictionaries replaced these in iOS 7. */
@interface NSString (UIStringDrawing)
- (CGSize)sizeWithFont:(UIFont *)font API_DEPRECATED_WITH_REPLACEMENT("-sizeWithAttributes:", ios(2.0, 7.0));
- (CGSize)sizeWithFont:(UIFont *)font forWidth:(CGFloat)width lineBreakMode:(NSLineBreakMode)lineBreakMode API_DEPRECATED_WITH_REPLACEMENT("-boundingRectWithSize:options:attributes:context:", ios(2.0, 7.0));
- (CGSize)drawAtPoint:(CGPoint)point withFont:(UIFont *)font API_DEPRECATED_WITH_REPLACEMENT("-drawAtPoint:withAttributes:", ios(2.0, 7.0));
- (CGSize)drawAtPoint:(CGPoint)point forWidth:(CGFloat)width withFont:(UIFont *)font lineBreakMode:(NSLineBreakMode)lineBreakMode API_DEPRECATED_WITH_REPLACEMENT("-drawInRect:withAttributes:", ios(2.0, 7.0));
- (CGSize)sizeWithFont:(UIFont *)font constrainedToSize:(CGSize)size API_DEPRECATED_WITH_REPLACEMENT("-boundingRectWithSize:options:attributes:context:", ios(2.0, 7.0));
- (CGSize)sizeWithFont:(UIFont *)font constrainedToSize:(CGSize)size lineBreakMode:(NSLineBreakMode)lineBreakMode API_DEPRECATED_WITH_REPLACEMENT("-boundingRectWithSize:options:attributes:context:", ios(2.0, 7.0));
- (CGSize)drawInRect:(CGRect)rect withFont:(UIFont *)font API_DEPRECATED_WITH_REPLACEMENT("-drawInRect:withAttributes:", ios(2.0, 7.0));
- (CGSize)drawInRect:(CGRect)rect withFont:(UIFont *)font lineBreakMode:(NSLineBreakMode)lineBreakMode API_DEPRECATED_WITH_REPLACEMENT("-drawInRect:withAttributes:", ios(2.0, 7.0));
- (CGSize)drawInRect:(CGRect)rect withFont:(UIFont *)font lineBreakMode:(NSLineBreakMode)lineBreakMode alignment:(NSTextAlignment)alignment API_DEPRECATED_WITH_REPLACEMENT("-drawInRect:withAttributes:", ios(2.0, 7.0));
@end
NS_ASSUME_NONNULL_END
