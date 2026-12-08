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
- (void)touchesEstimatedPropertiesUpdated:(NSSet<UITouch *> *)touches;
- (void)pressesBegan:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event;
- (void)pressesChanged:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event;
- (void)pressesEnded:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event;
- (void)pressesCancelled:(NSSet<UIPress *> *)presses withEvent:(nullable UIPressesEvent *)event;
- (void)motionBegan:(UIEventSubtype)motion withEvent:(nullable UIEvent *)event;
- (void)motionEnded:(UIEventSubtype)motion withEvent:(nullable UIEvent *)event;
- (void)motionCancelled:(UIEventSubtype)motion withEvent:(nullable UIEvent *)event;
- (void)remoteControlReceivedWithEvent:(nullable UIEvent *)event;
- (BOOL)canPerformAction:(SEL)action withSender:(nullable id)sender;
- (nullable id)targetForAction:(SEL)action withSender:(nullable id)sender;
- (void)validateCommand:(UICommand *)command API_AVAILABLE(ios(13.0));
@property (nullable, nonatomic, readonly) NSUndoManager *undoManager;
@end
@interface UIResponder (UIResponderKeyCommands)
@property (nullable, nonatomic, readonly) NSArray<UIKeyCommand *> *keyCommands;
@end
@interface UIResponder (UIResponderInputViewAdditions)
@property (nullable, nonatomic, readonly, strong) __kindof UIView *inputView;
@property (nullable, nonatomic, readonly, strong) __kindof UIView *inputAccessoryView;
@property (nullable, nonatomic, readonly, strong) UIInputViewController *inputViewController;
@property (nullable, nonatomic, readonly, strong) UIInputViewController *inputAccessoryViewController;
@property (nullable, nonatomic, readonly, strong) UITextInputMode *textInputMode;
@property (nullable, nonatomic, readonly, strong) NSString *textInputContextIdentifier;
+ (void)clearTextInputContextIdentifier:(NSString *)identifier;
- (void)reloadInputViews;
@end
UIKIT_EXTERN NSString *const UIKeyInputUpArrow;
UIKIT_EXTERN NSString *const UIKeyInputDownArrow;
UIKIT_EXTERN NSString *const UIKeyInputLeftArrow;
UIKIT_EXTERN NSString *const UIKeyInputRightArrow;
UIKIT_EXTERN NSString *const UIKeyInputEscape;
UIKIT_EXTERN NSString *const UIKeyInputPageUp;
UIKIT_EXTERN NSString *const UIKeyInputPageDown;
UIKIT_EXTERN NSString *const UIKeyInputHome;
UIKIT_EXTERN NSString *const UIKeyInputEnd;
UIKIT_EXTERN NSString *const UIKeyInputF1;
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
UIKIT_EXTERN NSString *const UIKeyInputDelete;
@interface UIResponder (ActivityContinuation)
@property (nullable, nonatomic, strong) NSUserActivity *userActivity;
- (void)updateUserActivityState:(NSUserActivity *)activity;
- (void)restoreUserActivityState:(NSUserActivity *)activity;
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
