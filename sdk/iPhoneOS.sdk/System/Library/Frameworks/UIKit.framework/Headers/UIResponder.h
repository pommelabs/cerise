/* cerise: UIResponder. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIEvent.h>
#import <UIKit/UIPasteConfigurationSupporting.h>
NS_ASSUME_NONNULL_BEGIN
@class UIPress, UIPressesEvent, UIKeyCommand, UIView, UIInputViewController, UITextInputMode, UICommand;
@protocol UIResponderStandardEditActions <NSObject>
@optional
- (void)cut:(nullable id)sender;
- (void)copy:(nullable id)sender;
- (void)paste:(nullable id)sender;
- (void)pasteAndMatchStyle:(nullable id)sender;
- (void)select:(nullable id)sender;
- (void)selectAll:(nullable id)sender;
- (void)delete:(nullable id)sender;
- (void)makeTextWritingDirectionLeftToRight:(nullable id)sender;
- (void)makeTextWritingDirectionRightToLeft:(nullable id)sender;
- (void)toggleBoldface:(nullable id)sender;
- (void)toggleItalics:(nullable id)sender;
- (void)toggleUnderline:(nullable id)sender;
- (void)increaseSize:(nullable id)sender;
- (void)decreaseSize:(nullable id)sender;
- (void)find:(nullable id)sender;
@end
UIKIT_EXTERN NS_SWIFT_UI_ACTOR
@interface UIResponder : NSObject <UIResponderStandardEditActions>
@property (nonatomic, readonly, nullable) UIResponder *nextResponder;
@property (nonatomic, readonly) BOOL canBecomeFirstResponder;
- (BOOL)becomeFirstResponder;
@property (nonatomic, readonly) BOOL canResignFirstResponder;
- (BOOL)resignFirstResponder;
@property (nonatomic, readonly) BOOL isFirstResponder;
- (void)touchesBegan:(NSSet<UITouch *> *)touches withEvent:(nullable UIEvent *)event;
- (void)touchesMoved:(NSSet<UITouch *> *)touches withEvent:(nullable UIEvent *)event;
- (void)touchesEnded:(NSSet<UITouch *> *)touches withEvent:(nullable UIEvent *)event;
- (void)touchesCancelled:(NSSet<UITouch *> *)touches withEvent:(nullable UIEvent *)event;
- (void)touchesEstimatedPropertiesUpdated:(NSSet<UITouch *> *)touches API_AVAILABLE(ios(9.1));
- (void)pressesBegan:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event API_AVAILABLE(ios(9.0));
- (void)pressesChanged:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event API_AVAILABLE(ios(9.0));
- (void)pressesEnded:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event API_AVAILABLE(ios(9.0));
- (void)pressesCancelled:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event API_AVAILABLE(ios(9.0));
- (void)motionBegan:(UIEventSubtype)motion withEvent:(nullable UIEvent *)event;
- (void)motionEnded:(UIEventSubtype)motion withEvent:(nullable UIEvent *)event;
- (void)motionCancelled:(UIEventSubtype)motion withEvent:(nullable UIEvent *)event;
- (void)remoteControlReceivedWithEvent:(nullable UIEvent *)event API_AVAILABLE(ios(4.0));
- (BOOL)canPerformAction:(SEL)action withSender:(nullable id)sender;
- (nullable id)targetForAction:(SEL)action withSender:(nullable id)sender API_AVAILABLE(ios(7.0));
- (void)validateCommand:(UICommand *)command API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, readonly) NSUndoManager *undoManager;
@end
@interface UIResponder (UIResponderKeyCommands)
@property (nullable, nonatomic, readonly) NSArray<UIKeyCommand *> *keyCommands API_AVAILABLE(ios(7.0));
@end
@interface UIResponder (UIResponderInputViewAdditions)
@property (nullable, nonatomic, readonly, strong) __kindof UIView *inputView API_AVAILABLE(ios(3.2));
@property (nullable, nonatomic, readonly, strong) __kindof UIView *inputAccessoryView API_AVAILABLE(ios(3.2));
@property (nullable, nonatomic, readonly, strong) UIInputViewController *inputViewController API_AVAILABLE(ios(8.0));
@property (nullable, nonatomic, readonly, strong) UIInputViewController *inputAccessoryViewController API_AVAILABLE(ios(8.0));
@property (nullable, nonatomic, readonly, strong) UITextInputMode *textInputMode API_AVAILABLE(ios(7.0));
@property (nullable, nonatomic, readonly, strong) NSString *textInputContextIdentifier API_AVAILABLE(ios(7.0));
+ (void)clearTextInputContextIdentifier:(NSString *)identifier API_AVAILABLE(ios(7.0));
- (void)reloadInputViews API_AVAILABLE(ios(3.2));
@end
UIKIT_EXTERN NSString *const UIKeyInputUpArrow API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSString *const UIKeyInputDownArrow API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSString *const UIKeyInputLeftArrow API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSString *const UIKeyInputRightArrow API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSString *const UIKeyInputEscape API_AVAILABLE(ios(7.0));
UIKIT_EXTERN NSString *const UIKeyInputPageUp API_AVAILABLE(ios(8.0));
UIKIT_EXTERN NSString *const UIKeyInputPageDown API_AVAILABLE(ios(8.0));
UIKIT_EXTERN NSString *const UIKeyInputHome API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputEnd API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF1 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF2 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF3 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF4 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF5 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF6 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF7 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF8 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF9 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF10 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF11 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputF12 API_AVAILABLE(ios(13.4));
UIKIT_EXTERN NSString *const UIKeyInputDelete API_AVAILABLE(ios(15.0));
@interface UIResponder (ActivityContinuation)
@property (nullable, nonatomic, strong) NSUserActivity *userActivity API_AVAILABLE(ios(8.0));
- (void)updateUserActivityState:(NSUserActivity *)activity API_AVAILABLE(ios(8.0));
- (void)restoreUserActivityState:(NSUserActivity *)activity API_AVAILABLE(ios(8.0));
@end
@interface UIResponder (UIPasteConfigurationSupporting) <UIPasteConfigurationSupporting>
@end
@class UIMenuSystem;
@protocol UIMenuBuilder;
@interface UIResponder (UIMenuBuilder)
- (void)buildMenuWithBuilder:(id<UIMenuBuilder>)builder NS_SWIFT_NAME(buildMenu(with:)) API_AVAILABLE(ios(13.0));
- (void)validateCommand:(UICommand *)command NS_SWIFT_NAME(validate(_:)) API_AVAILABLE(ios(13.0));
@end
@class UITextInputAssistantItem;
@interface UIResponder (UITextInputAssistantItem)
@property (nonatomic, readonly, strong) UITextInputAssistantItem *inputAssistantItem API_AVAILABLE(ios(9.0));
@end
NS_ASSUME_NONNULL_END
