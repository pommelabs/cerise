/* cerise: UIPencilInteraction, from Apple's public UIKit documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIInteraction.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UIPencilInteractionDelegate;
typedef NS_ENUM(NSInteger, UIPencilPreferredAction) {
    UIPencilPreferredActionIgnore = 0,
    UIPencilPreferredActionSwitchEraser,
    UIPencilPreferredActionSwitchPrevious,
    UIPencilPreferredActionShowColorPalette,
    UIPencilPreferredActionShowInkAttributes API_AVAILABLE(ios(16.0)),
    UIPencilPreferredActionShowContextualPalette API_AVAILABLE(ios(17.5)),
    UIPencilPreferredActionRunSystemShortcut API_AVAILABLE(ios(17.5)),
} API_AVAILABLE(ios(12.1));
UIKIT_EXTERN API_AVAILABLE(ios(12.1)) NS_SWIFT_UI_ACTOR
@interface UIPencilInteraction : NSObject <UIInteraction>
@property (class, nonatomic, readonly) UIPencilPreferredAction preferredTapAction;
@property (class, nonatomic, readonly) BOOL prefersPencilOnlyDrawing API_AVAILABLE(ios(14.0));
@property (nonatomic, weak, nullable) id<UIPencilInteractionDelegate> delegate;
@property (nonatomic, getter=isEnabled) BOOL enabled;
@end
API_AVAILABLE(ios(12.1)) NS_SWIFT_UI_ACTOR
@protocol UIPencilInteractionDelegate <NSObject>
@optional
- (void)pencilInteractionDidTap:(UIPencilInteraction *)interaction;
@end
NS_ASSUME_NONNULL_END
