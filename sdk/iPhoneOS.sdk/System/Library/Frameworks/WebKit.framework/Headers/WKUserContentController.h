/* cerise: WKUserContentController: a web view's user scripts and script
   message handlers. */
#import <WebKit/WKFoundation.h>
#import <WebKit/WKScriptMessageHandler.h>
NS_ASSUME_NONNULL_BEGIN
@class WKUserScript;
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKUserContentController : NSObject <NSSecureCoding>
@property (nonatomic, readonly, copy) NSArray<WKUserScript *> *userScripts;
- (void)addUserScript:(WKUserScript *)userScript;
- (void)removeAllUserScripts;
- (void)addScriptMessageHandler:(id <WKScriptMessageHandler>)scriptMessageHandler name:(NSString *)name;
- (void)removeScriptMessageHandlerForName:(NSString *)name;
- (void)removeAllScriptMessageHandlers API_AVAILABLE(ios(14.0));
@end
NS_ASSUME_NONNULL_END
