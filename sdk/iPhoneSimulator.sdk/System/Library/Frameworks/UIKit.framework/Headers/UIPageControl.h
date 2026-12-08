/* cerise: UIPageControl, the row of dots for paged content. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIControl.h>
NS_ASSUME_NONNULL_BEGIN
@class UIColor, UIImage;
typedef NS_ENUM(NSInteger, UIPageControlInteractionState) {
    UIPageControlInteractionStateNone = 0,
    UIPageControlInteractionStateDiscrete = 1,
    UIPageControlInteractionStateContinuous = 2,
} API_AVAILABLE(ios(14.0));
typedef NS_ENUM(NSInteger, UIPageControlBackgroundStyle) {
    UIPageControlBackgroundStyleAutomatic = 0,
    UIPageControlBackgroundStyleProminent = 1,
    UIPageControlBackgroundStyleMinimal = 2,
} API_AVAILABLE(ios(14.0));
typedef NS_ENUM(NSInteger, UIPageControlDirection) {
    UIPageControlDirectionNatural = 0,
    UIPageControlDirectionLeftToRight = 1,
    UIPageControlDirectionRightToLeft = 2,
    UIPageControlDirectionTopToBottom = 3,
    UIPageControlDirectionBottomToTop = 4,
} API_AVAILABLE(ios(16.0));
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIPageControl : UIControl
- (instancetype)initWithFrame:(CGRect)frame NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
@property (nonatomic) NSInteger numberOfPages;
@property (nonatomic) NSInteger currentPage;
@property (nonatomic) BOOL hidesForSinglePage;
@property (nullable, nonatomic, strong) UIColor *pageIndicatorTintColor API_AVAILABLE(ios(6.0));
@property (nullable, nonatomic, strong) UIColor *currentPageIndicatorTintColor API_AVAILABLE(ios(6.0));
@property (nonatomic) UIPageControlBackgroundStyle backgroundStyle API_AVAILABLE(ios(14.0));
@property (nonatomic) UIPageControlDirection direction API_AVAILABLE(ios(16.0));
@property (nonatomic, readonly) UIPageControlInteractionState interactionState API_AVAILABLE(ios(14.0));
@property (nonatomic) BOOL allowsContinuousInteraction API_AVAILABLE(ios(14.0));
@property (nullable, nonatomic, strong) UIImage *preferredIndicatorImage API_AVAILABLE(ios(14.0));
- (nullable UIImage *)indicatorImageForPage:(NSInteger)page API_AVAILABLE(ios(14.0));
- (void)setIndicatorImage:(nullable UIImage *)image forPage:(NSInteger)page API_AVAILABLE(ios(14.0));
@property (nullable, nonatomic, strong) UIImage *preferredCurrentPageIndicatorImage API_AVAILABLE(ios(16.0));
- (nullable UIImage *)currentPageIndicatorImageForPage:(NSInteger)page API_AVAILABLE(ios(16.0));
- (void)setCurrentPageIndicatorImage:(nullable UIImage *)image forPage:(NSInteger)page API_AVAILABLE(ios(16.0));
- (CGSize)sizeForNumberOfPages:(NSInteger)pageCount;
@property (nonatomic) BOOL defersCurrentPageDisplay API_DEPRECATED("", ios(2.0, 14.0));
- (void)updateCurrentPageDisplay API_DEPRECATED("", ios(2.0, 14.0));
@end
NS_ASSUME_NONNULL_END
