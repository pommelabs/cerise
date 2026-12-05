/* cerise: INVoiceShortcutCenter, the app's shortcuts added to Siri. */
#import <Intents/INVoiceShortcut.h>
NS_ASSUME_NONNULL_BEGIN
INTENTS_EXTERN API_AVAILABLE(ios(12.0))
@interface INVoiceShortcutCenter : NSObject
@property (class, readonly, strong, NS_NONATOMIC_IOSONLY) INVoiceShortcutCenter *sharedCenter NS_SWIFT_NAME(shared);
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
- (void)getAllVoiceShortcutsWithCompletion:(void (^)(NSArray<INVoiceShortcut *> * _Nullable voiceShortcuts, NSError * _Nullable error))completionHandler;
- (void)getVoiceShortcutWithIdentifier:(NSUUID *)identifier completion:(void (^)(INVoiceShortcut * _Nullable voiceShortcut, NSError * _Nullable error))completionHandler NS_SWIFT_NAME(getVoiceShortcut(with:completion:));
- (void)setShortcutSuggestions:(NSArray<INShortcut *> *)suggestions;
@end
NS_ASSUME_NONNULL_END
