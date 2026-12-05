/* cerise: INUIAddVoiceShortcutButton, the "Add to Siri" button. */
#import <UIKit/UIKit.h>
#import <Intents/Intents.h>
#import <IntentsUI/INUIAddVoiceShortcutViewController.h>
#import <IntentsUI/INUIEditVoiceShortcutViewController.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSUInteger, INUIAddVoiceShortcutButtonStyle) {
  INUIAddVoiceShortcutButtonStyleWhite = 0,
  INUIAddVoiceShortcutButtonStyleWhiteOutline,
  INUIAddVoiceShortcutButtonStyleBlack,
  INUIAddVoiceShortcutButtonStyleBlackOutline,
  INUIAddVoiceShortcutButtonStyleAutomatic API_AVAILABLE(ios(13.0)),
  INUIAddVoiceShortcutButtonStyleAutomaticOutline API_AVAILABLE(ios(13.0)),
} API_AVAILABLE(ios(12.0));
@protocol INUIAddVoiceShortcutButtonDelegate;
API_AVAILABLE(ios(12.0))
@interface INUIAddVoiceShortcutButton : UIButton
- (instancetype)initWithStyle:(INUIAddVoiceShortcutButtonStyle)style NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly) INUIAddVoiceShortcutButtonStyle style;
@property (nonatomic, weak, nullable) id<INUIAddVoiceShortcutButtonDelegate> delegate;
@property (nonatomic, strong, nullable) INShortcut *shortcut;
@property (nonatomic, assign) CGFloat cornerRadius API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(12.0))
@protocol INUIAddVoiceShortcutButtonDelegate <NSObject>
- (void)presentAddVoiceShortcutViewController:(INUIAddVoiceShortcutViewController *)addVoiceShortcutViewController forAddVoiceShortcutButton:(INUIAddVoiceShortcutButton *)addVoiceShortcutButton;
- (void)presentEditVoiceShortcutViewController:(INUIEditVoiceShortcutViewController *)editVoiceShortcutViewController forAddVoiceShortcutButton:(INUIAddVoiceShortcutButton *)addVoiceShortcutButton;
@end
NS_ASSUME_NONNULL_END
