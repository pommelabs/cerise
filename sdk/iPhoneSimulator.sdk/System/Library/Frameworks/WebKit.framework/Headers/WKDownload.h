/* cerise: WKDownload and its delegate, a file a web view downloads. */
#import <WebKit/WKFoundation.h>
NS_ASSUME_NONNULL_BEGIN
@class WKDownload, WKWebView;
typedef NS_ENUM(NSInteger, WKDownloadRedirectPolicy) {
    WKDownloadRedirectPolicyCancel,
    WKDownloadRedirectPolicyAllow,
} API_AVAILABLE(ios(14.5));
typedef NS_ENUM(NSInteger, WKDownloadPlaceholderPolicy) {
    WKDownloadPlaceholderPolicyDisable,
    WKDownloadPlaceholderPolicyEnable,
} API_AVAILABLE(ios(18.2));
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.5))
@protocol WKDownloadDelegate <NSObject>
@required
- (void)download:(WKDownload *)download decideDestinationUsingResponse:(NSURLResponse *)response suggestedFilename:(NSString *)suggestedFilename completionHandler:(WK_SWIFT_UI_ACTOR void (^)(NSURL * _Nullable destination))completionHandler;
@optional
- (void)download:(WKDownload *)download willPerformHTTPRedirection:(NSHTTPURLResponse *)response newRequest:(NSURLRequest *)request decisionHandler:(WK_SWIFT_UI_ACTOR void (^)(WKDownloadRedirectPolicy))decisionHandler;
- (void)download:(WKDownload *)download didReceiveAuthenticationChallenge:(NSURLAuthenticationChallenge *)challenge completionHandler:(WK_SWIFT_UI_ACTOR void (^)(NSURLSessionAuthChallengeDisposition disposition, NSURLCredential * _Nullable credential))completionHandler;
- (void)downloadDidFinish:(WKDownload *)download;
- (void)download:(WKDownload *)download didFailWithError:(NSError *)error resumeData:(nullable NSData *)resumeData;
@end
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(14.5))
@interface WKDownload : NSObject <NSProgressReporting>
@property (nonatomic, readonly, nullable) NSURLRequest *originalRequest;
@property (nonatomic, readonly, weak, nullable) WKWebView *webView;
@property (nonatomic, weak, nullable) id <WKDownloadDelegate> delegate;
@property (nonatomic, readonly) BOOL isUserInitiated API_AVAILABLE(ios(18.2));
- (void)cancel:(nullable WK_SWIFT_UI_ACTOR void (^)(NSData * _Nullable resumeData))completionHandler;
@end
NS_ASSUME_NONNULL_END
