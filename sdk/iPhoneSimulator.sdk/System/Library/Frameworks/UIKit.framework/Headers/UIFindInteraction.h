/* cerise: UIFindInteraction, the find navigator of a view whose text can
   be searched. Written from Apple's UIKit documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIView.h>
NS_ASSUME_NONNULL_BEGIN
@class UIFindInteraction, UIFindSession;
NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(16.0))
@protocol UIFindInteractionDelegate <NSObject>
- (nullable UIFindSession *)findInteraction:(UIFindInteraction *)interaction sessionForView:(UIView *)view;
@optional
- (void)findInteraction:(UIFindInteraction *)interaction didBeginFindSession:(UIFindSession *)session;
- (void)findInteraction:(UIFindInteraction *)interaction didEndFindSession:(UIFindSession *)session;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(16.0))
@interface UIFindSession : NSObject
@property (nonatomic, readonly) NSInteger resultCount;
@property (nonatomic, readonly) NSInteger highlightedResultIndex;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR API_AVAILABLE(ios(16.0))
@interface UIFindInteraction : NSObject <UIInteraction>
@property (nonatomic, readonly, getter=isFindNavigatorVisible) BOOL findNavigatorVisible;
@property (nonatomic, readonly, nullable) UIFindSession *activeFindSession;
@property (nonatomic, copy, nullable) NSString *searchText;
@property (nonatomic, copy, nullable) NSString *replacementText;
@property (nonatomic, readonly, weak) id<UIFindInteractionDelegate> delegate;
- (instancetype)initWithSessionDelegate:(id<UIFindInteractionDelegate>)sessionDelegate NS_DESIGNATED_INITIALIZER;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
- (void)presentFindNavigatorShowingReplace:(BOOL)showingReplace NS_SWIFT_NAME(presentFindNavigator(showingReplace:));
- (void)dismissFindNavigator;
- (void)findNext;
- (void)findPrevious;
- (void)updateResultCount;
@end
NS_ASSUME_NONNULL_END
