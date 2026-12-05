/* cerise: LPMetadataProvider, which loads a page to read its metadata. Each
   provider fetches once. */
#import <LinkPresentation/LPFoundation.h>
#import <LinkPresentation/LPLinkMetadata.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface LPMetadataProvider : NSObject
- (void)startFetchingMetadataForURL:(NSURL *)URL completionHandler:(void (^)(LPLinkMetadata * _Nullable metadata, NSError * _Nullable error))completionHandler;
- (void)startFetchingMetadataForRequest:(NSURLRequest *)request completionHandler:(void (^)(LPLinkMetadata * _Nullable metadata, NSError * _Nullable error))completionHandler API_AVAILABLE(ios(15.0));
- (void)cancel;
/* Whether to load the icon, image and video as well (default YES). */
@property (nonatomic) BOOL shouldFetchSubresources;
/* Seconds before the fetch gives up (default 30). */
@property (nonatomic) NSTimeInterval timeout;
@end
NS_ASSUME_NONNULL_END
