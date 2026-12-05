/* cerise: INUIAddVoiceShortcutViewController, the system screen that adds a
   shortcut to Siri with a phrase. */
#import <UIKit/UIKit.h>
#import <Intents/Intents.h>
NS_ASSUME_NONNULL_BEGIN
@protocol INUIAddVoiceShortcutViewControllerDelegate;
API_AVAILABLE(ios(12.0))
@interface INUIAddVoiceShortcutViewController : UIViewController
@property (nonatomic, nullable, weak) id<INUIAddVoiceShortcutViewControllerDelegate> delegate;
- (instancetype)initWithShortcut:(INShortcut *)shortcut;
- (instancetype)initWithNibName:(nullable NSString *)nibNameOrNil bundle:(nullable NSBundle *)nibBundleOrNil NS_UNAVAILABLE;
- (nullable instancetype)initWithCoder:(NSCoder *)aDecoder NS_UNAVAILABLE;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
API_AVAILABLE(ios(12.0))
@protocol INUIAddVoiceShortcutViewControllerDelegate <NSObject>
- (void)addVoiceShortcutViewController:(INUIAddVoiceShortcutViewController *)controller didFinishWithVoiceShortcut:(nullable INVoiceShortcut *)voiceShortcut error:(nullable NSError *)error;
- (void)addVoiceShortcutViewControllerDidCancel:(INUIAddVoiceShortcutViewController *)controller;
@end
NS_ASSUME_NONNULL_END
