/* cerise: UITextDraggable and UITextDroppable, the drag and drop that text
   fields and text views give their text. Written from Apple's public
   documentation (developer.apple.com/documentation/uikit/uitextdraggable). */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UITextInput.h>
#import <UIKit/UIDragDropInteraction.h>
#import <UIKit/UITextField.h>
#import <UIKit/UITextView.h>
NS_ASSUME_NONNULL_BEGIN
NS_SWIFT_UI_ACTOR
@protocol UITextDraggable <UITextInput>
/* The interaction that drags the selected text; nil where text can't be dragged. */
@property (nonatomic, readonly, nullable) UIDragInteraction *textDragInteraction;
/* Whether a drag is in progress from this view. */
@property (nonatomic, readonly, getter=isTextDragActive) BOOL textDragActive;
@end
NS_SWIFT_UI_ACTOR
@protocol UITextDroppable <UITextInput>
/* The interaction that takes text dropped on this view. */
@property (nonatomic, readonly, nullable) UIDropInteraction *textDropInteraction;
/* Whether a drop is over this view. */
@property (nonatomic, readonly, getter=isTextDropActive) BOOL textDropActive;
@end
@interface UITextField (UITextDragging) <UITextDraggable, UITextDroppable>
@end
@interface UITextView (UITextDragging) <UITextDraggable, UITextDroppable>
@end
NS_ASSUME_NONNULL_END
