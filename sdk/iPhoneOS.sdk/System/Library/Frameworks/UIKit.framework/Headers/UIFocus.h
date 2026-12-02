/* cerise: UIFocus. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIView, UIFocusUpdateContext, UIFocusAnimationCoordinator;
@protocol UICoordinateSpace;
@protocol UIFocusEnvironment <NSObject>
@property (nonatomic, copy, readonly) NSArray<id<UIFocusEnvironment>> *preferredFocusEnvironments;
@property (nonatomic, weak, readonly, nullable) id<UIFocusEnvironment> parentFocusEnvironment;
- (void)setNeedsFocusUpdate;
- (void)updateFocusIfNeeded;
- (BOOL)shouldUpdateFocusInContext:(UIFocusUpdateContext *)context;
- (void)didUpdateFocusInContext:(UIFocusUpdateContext *)context withAnimationCoordinator:(UIFocusAnimationCoordinator *)coordinator;
@end
@protocol UIFocusItem <UIFocusEnvironment>
@property (nonatomic, readonly) BOOL canBecomeFocused;
@property (nonatomic, readonly) CGRect frame;
@property (nonatomic, readonly, getter=isFocused) BOOL focused;
@end
@protocol UIFocusItemContainer <NSObject>
@property (nonatomic, readonly, strong) id<UICoordinateSpace> coordinateSpace;
- (NSArray<id<UIFocusItem>> *)focusItemsInRect:(CGRect)rect;
@end
@protocol UIFocusItemScrollableContainer <UIFocusItemContainer>
@property (nonatomic, readwrite) CGPoint contentOffset;
@property (nonatomic, readonly) CGSize contentSize;
@property (nonatomic, readonly) CGSize visibleSize;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIFocusUpdateContext : NSObject
@property (nonatomic, weak, readonly, nullable) id<UIFocusItem> previouslyFocusedItem;
@property (nonatomic, weak, readonly, nullable) id<UIFocusItem> nextFocusedItem;
@property (nonatomic, weak, readonly, nullable) UIView *previouslyFocusedView;
@property (nonatomic, weak, readonly, nullable) UIView *nextFocusedView;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIFocusAnimationCoordinator : NSObject
- (void)addCoordinatedAnimations:(nullable void (^)(void))animations completion:(nullable void (^)(void))completion;
@end
NS_ASSUME_NONNULL_END
