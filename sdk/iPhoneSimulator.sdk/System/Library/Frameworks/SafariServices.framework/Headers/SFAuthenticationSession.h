/* cerise: SFAuthenticationSession, the web sign-in session that
   ASWebAuthenticationSession replaced. */
#import <Foundation/Foundation.h>
#import <SafariServices/SFFoundation.h>
NS_ASSUME_NONNULL_BEGIN
SF_EXTERN NSErrorDomain const SFAuthenticationErrorDomain API_DEPRECATED("Use ASWebAuthenticationSessionErrorDomain", ios(11.0, 12.0));
typedef NS_ERROR_ENUM(SFAuthenticationErrorDomain, SFAuthenticationError) {
    SFAuthenticationErrorCanceledLogin = 1,
} API_DEPRECATED("Use ASWebAuthenticationSessionErrorCode", ios(11.0, 12.0));
typedef void (^SFAuthenticationCompletionHandler)(NSURL *_Nullable callbackURL, NSError *_Nullable error) API_DEPRECATED("Use ASWebAuthenticationSessionCompletionHandler", ios(11.0, 12.0));
API_DEPRECATED_WITH_REPLACEMENT("ASWebAuthenticationSession", ios(11.0, 12.0))
API_AVAILABLE(ios(11.0))
@interface SFAuthenticationSession : NSObject
- (instancetype)initWithURL:(NSURL *)URL callbackURLScheme:(nullable NSString *)callbackURLScheme completionHandler:(SFAuthenticationCompletionHandler)completionHandler NS_DESIGNATED_INITIALIZER;
- (BOOL)start;
- (void)cancel;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
