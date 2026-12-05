/* cerise: NSExtensionContext, an app extension's link to the app that
   invoked it: the items it was given and how it finishes. */
#import <Foundation/NSExtensionItem.h>
NS_ASSUME_NONNULL_BEGIN
@class NSURL, NSError;
API_AVAILABLE(ios(8.0))
@interface NSExtensionContext : NSObject
@property (readonly, copy, NS_NONATOMIC_IOSONLY) NSArray *inputItems;
- (void)completeRequestReturningItems:(nullable NSArray *)items completionHandler:(void (^ _Nullable)(BOOL expired))completionHandler NS_SWIFT_NAME(completeRequest(returningItems:completionHandler:));
- (void)cancelRequestWithError:(NSError *)error NS_SWIFT_NAME(cancelRequest(withError:));
- (void)openURL:(NSURL *)URL completionHandler:(void (^ _Nullable)(BOOL success))completionHandler;
@end
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionItemsAndErrorsKey API_AVAILABLE(ios(8.0));
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionHostWillEnterForegroundNotification API_AVAILABLE(ios(8.2));
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionHostDidEnterBackgroundNotification API_AVAILABLE(ios(8.2));
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionHostWillResignActiveNotification API_AVAILABLE(ios(8.2));
FOUNDATION_EXTERN NSString * _Null_unspecified const NSExtensionHostDidBecomeActiveNotification API_AVAILABLE(ios(8.2));
NS_ASSUME_NONNULL_END
