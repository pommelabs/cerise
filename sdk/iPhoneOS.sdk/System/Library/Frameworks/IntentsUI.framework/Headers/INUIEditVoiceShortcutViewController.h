/* cerise: INUIEditVoiceShortcutViewController, the system screen that
   changes or deletes a shortcut added to Siri. */
#import <UIKit/UIKit.h>
#import <Intents/Intents.h>
NS_ASSUME_NONNULL_BEGIN
@protocol INUIEditVoiceShortcutViewControllerDelegate;
API_AVAILABLE(ios(12.0))
@interface INUIEditVoiceShortcutViewController : UIViewController
@property (nonatomic, nullable, weak) id<INUIEditVoiceShortcutViewControllerDelegate> delegate;
- (instancetype)initWithVoiceShortcut:(INVoiceShortcut *)voiceShortcut;
- (instancetype)initWithNibName:(nullable NSString *)nibNameOrNil bundle:(nullable NSBundle *)nibBundleOrNil NS_UNAVAILABLE;
- (nullable instancetype)initWithCoder:(NSCoder *)aDecoder NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(12.0))
@protocol INUIEditVoiceShortcutViewControllerDelegate <NSObject>
- (void)editVoiceShortcutViewController:(INUIEditVoiceShortcutViewController *)controller didUpdateVoiceShortcut:(nullable INVoiceShortcut *)voiceShortcut error:(nullable NSError *)error;
- (void)editVoiceShortcutViewController:(INUIEditVoiceShortcutViewController *)controller didDeleteVoiceShortcutWithIdentifier:(NSUUID *)deletedVoiceShortcutIdentifier;
- (void)editVoiceShortcutViewControllerDidCancel:(INUIEditVoiceShortcutViewController *)controller;
@end
NS_ASSUME_NONNULL_END
