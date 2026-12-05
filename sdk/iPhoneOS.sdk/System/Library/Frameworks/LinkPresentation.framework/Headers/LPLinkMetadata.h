/* cerise: LPLinkMetadata, what a rich link shows for a URL. */
#import <LinkPresentation/LPFoundation.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0))
@interface LPLinkMetadata : NSObject <NSCopying, NSSecureCoding>
/* The URL the fetch started from, and the one it ended at after redirects. */
@property (nonatomic, retain, nullable) NSURL *originalURL;
@property (nonatomic, retain, nullable) NSURL *URL;
@property (nonatomic, copy, nullable) NSString *title;
/* Providers for the page's icon, representative image and video. */
@property (nonatomic, retain, nullable) NSItemProvider *iconProvider;
@property (nonatomic, retain, nullable) NSItemProvider *imageProvider;
@property (nonatomic, retain, nullable) NSItemProvider *videoProvider;
/* A video to play from the network, rather than a local one. */
@property (nonatomic, retain, nullable) NSURL *remoteVideoURL;
@end
NS_ASSUME_NONNULL_END
