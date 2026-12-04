/* cerise: WebKit's error domain and codes. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
WK_EXTERN NSString * const WKErrorDomain API_AVAILABLE(ios(8.0));
typedef NS_ERROR_ENUM(WKErrorDomain, WKErrorCode) {
    WKErrorUnknown = 1,
    WKErrorWebContentProcessTerminated,
    WKErrorWebViewInvalidated,
    WKErrorJavaScriptExceptionOccurred,
    WKErrorJavaScriptResultTypeIsUnsupported API_AVAILABLE(ios(9.0)),
    WKErrorContentRuleListStoreCompileFailed API_AVAILABLE(ios(11.0)),
    WKErrorContentRuleListStoreLookUpFailed API_AVAILABLE(ios(11.0)),
    WKErrorContentRuleListStoreRemoveFailed API_AVAILABLE(ios(11.0)),
    WKErrorContentRuleListStoreVersionMismatch API_AVAILABLE(ios(11.0)),
    WKErrorAttributedStringContentFailedToLoad API_AVAILABLE(ios(13.0)),
    WKErrorAttributedStringContentLoadTimedOut API_AVAILABLE(ios(13.0)),
    WKErrorJavaScriptInvalidFrameTarget API_AVAILABLE(ios(14.0)),
    WKErrorNavigationAppBoundDomain API_AVAILABLE(ios(14.0)),
    WKErrorJavaScriptAppBoundDomain API_AVAILABLE(ios(14.0)),
    WKErrorDuplicateCredential API_AVAILABLE(ios(17.0)),
    WKErrorMalformedCredential API_AVAILABLE(ios(17.0)),
    WKErrorCredentialNotFound API_AVAILABLE(ios(17.0)),
} API_AVAILABLE(ios(8.0));
NS_ASSUME_NONNULL_END
