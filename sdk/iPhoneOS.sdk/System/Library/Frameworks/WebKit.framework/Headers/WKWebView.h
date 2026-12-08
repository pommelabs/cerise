/* cerise: WKWebView. */
#import <WebKit/WKFoundation.h>
#import <Security/Security.h>
NS_ASSUME_NONNULL_BEGIN
@class WKBackForwardList, WKBackForwardListItem, WKContentWorld, WKDownload, WKFindConfiguration, WKFindResult, WKFrameInfo, WKNavigation, WKPDFConfiguration, WKSnapshotConfiguration, WKWebViewConfiguration;
@protocol WKNavigationDelegate, WKUIDelegate;
WK_SWIFT_UI_ACTOR API_AVAILABLE(ios(8.0))
@interface WKWebView : UIView
@property (nonatomic, readonly, copy) WKWebViewConfiguration *configuration;
@property (nullable, nonatomic, weak) id <WKNavigationDelegate> navigationDelegate;
@property (nullable, nonatomic, weak) id <WKUIDelegate> UIDelegate;
- (instancetype)initWithFrame:(CGRect)frame configuration:(WKWebViewConfiguration *)configuration NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (nullable WKNavigation *)loadRequest:(NSURLRequest *)request;
- (nullable WKNavigation *)loadFileURL:(NSURL *)URL allowingReadAccessToURL:(NSURL *)readAccessURL API_AVAILABLE(ios(9.0));
- (nullable WKNavigation *)loadHTMLString:(NSString *)string baseURL:(nullable NSURL *)baseURL;
- (nullable WKNavigation *)loadData:(NSData *)data MIMEType:(NSString *)MIMEType characterEncodingName:(NSString *)characterEncodingName baseURL:(NSURL *)baseURL API_AVAILABLE(ios(9.0));
@property (nullable, nonatomic, readonly, copy) NSString *title;
@property (nullable, nonatomic, readonly, copy) NSURL *URL;
@property (nonatomic, readonly, getter=isLoading) BOOL loading;
@property (nonatomic, readonly) double estimatedProgress;
@property (nonatomic, readonly) BOOL canGoBack;
@property (nonatomic, readonly) BOOL canGoForward;
- (nullable WKNavigation *)goBack;
- (nullable WKNavigation *)goForward;
- (nullable WKNavigation *)reload;
- (nullable WKNavigation *)reloadFromOrigin;
- (void)stopLoading;
- (void)evaluateJavaScript:(NSString *)javaScriptString completionHandler:(void (^ _Nullable)(_Nullable id, NSError * _Nullable error))completionHandler;
@property (nonatomic) BOOL allowsBackForwardNavigationGestures;
@property (nullable, nonatomic, copy) NSString *customUserAgent API_AVAILABLE(ios(9.0));
@property (nonatomic) BOOL allowsLinkPreview API_AVAILABLE(ios(9.0));
@property (nonatomic, readonly, strong) UIScrollView *scrollView;
@property (nonatomic, getter=isInspectable) BOOL inspectable API_AVAILABLE(ios(16.4));
@property (nonatomic, readonly, strong) WKBackForwardList *backForwardList;
- (nullable WKNavigation *)goToBackForwardListItem:(WKBackForwardListItem *)item;
@property (nonatomic, readonly) BOOL hasOnlySecureContent;
@property (nonatomic, readonly, nullable) SecTrustRef serverTrust API_AVAILABLE(ios(10.0));
- (void)evaluateJavaScript:(NSString *)javaScriptString inFrame:(nullable WKFrameInfo *)frame inContentWorld:(WKContentWorld *)contentWorld completionHandler:(void (^ _Nullable)(_Nullable id, NSError * _Nullable error))completionHandler NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
- (void)callAsyncJavaScript:(NSString *)functionBody arguments:(nullable NSDictionary<NSString *, id> *)arguments inFrame:(nullable WKFrameInfo *)frame inContentWorld:(WKContentWorld *)contentWorld completionHandler:(void (^ _Nullable)(_Nullable id, NSError * _Nullable error))completionHandler NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
- (void)takeSnapshotWithConfiguration:(nullable WKSnapshotConfiguration *)snapshotConfiguration completionHandler:(WK_SWIFT_UI_ACTOR void (^)(UIImage * _Nullable snapshotImage, NSError * _Nullable error))completionHandler API_AVAILABLE(ios(11.0));
- (void)createPDFWithConfiguration:(nullable WKPDFConfiguration *)pdfConfiguration completionHandler:(void (^)(NSData * _Nullable pdfDocumentData, NSError * _Nullable error))completionHandler NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
- (void)createWebArchiveDataWithCompletionHandler:(void (^)(NSData *, NSError *))completionHandler NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
- (void)findString:(NSString *)string withConfiguration:(nullable WKFindConfiguration *)configuration completionHandler:(void (^)(WKFindResult *result))completionHandler NS_REFINED_FOR_SWIFT API_AVAILABLE(ios(14.0));
@property (nonatomic) CGFloat pageZoom API_AVAILABLE(ios(14.0));
@property (nonatomic, copy, nullable) NSString *mediaType API_AVAILABLE(ios(14.0));
@property (nonatomic, nullable, copy) id interactionState API_AVAILABLE(ios(15.0));
@property (nonatomic, readonly, copy, nullable) UIColor *themeColor API_AVAILABLE(ios(15.0));
@property (nonatomic, null_resettable, copy) UIColor *underPageBackgroundColor API_AVAILABLE(ios(15.0));
@property (nonatomic, readonly, nullable) UIFindInteraction *findInteraction API_AVAILABLE(ios(16.0));
@property (nonatomic, readwrite, getter=isFindInteractionEnabled) BOOL findInteractionEnabled API_AVAILABLE(ios(16.0));
- (void)closeAllMediaPresentationsWithCompletionHandler:(nullable WK_SWIFT_UI_ACTOR void (^)(void))completionHandler API_AVAILABLE(ios(15.0));
- (void)pauseAllMediaPlaybackWithCompletionHandler:(nullable WK_SWIFT_UI_ACTOR void (^)(void))completionHandler API_AVAILABLE(ios(15.0));
- (void)setAllMediaPlaybackSuspended:(BOOL)suspended completionHandler:(nullable WK_SWIFT_UI_ACTOR void (^)(void))completionHandler API_AVAILABLE(ios(15.0));
- (void)startDownloadUsingRequest:(NSURLRequest *)request completionHandler:(WK_SWIFT_UI_ACTOR void (^)(WKDownload *))completionHandler NS_SWIFT_NAME(startDownload(using:completionHandler:)) API_AVAILABLE(ios(14.5));
- (void)resumeDownloadFromResumeData:(NSData *)resumeData completionHandler:(WK_SWIFT_UI_ACTOR void (^)(WKDownload *))completionHandler API_AVAILABLE(ios(14.5));
- (nullable WKNavigation *)loadSimulatedRequest:(NSURLRequest *)request response:(NSURLResponse *)response responseData:(NSData *)data API_AVAILABLE(ios(15.0));
- (nullable WKNavigation *)loadSimulatedRequest:(NSURLRequest *)request responseHTMLString:(NSString *)string API_AVAILABLE(ios(15.0));
+ (BOOL)handlesURLScheme:(NSString *)urlScheme API_AVAILABLE(ios(11.0));
@property (nonatomic) UIEdgeInsets obscuredContentInsets API_AVAILABLE(ios(26.0));
@end
NS_ASSUME_NONNULL_END
