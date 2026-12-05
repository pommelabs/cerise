/* cerise: LPLinkView, a view showing a link's metadata. */
#import <UIKit/UIKit.h>
#import <LinkPresentation/LPLinkMetadata.h>
NS_ASSUME_NONNULL_BEGIN
API_AVAILABLE(ios(13.0)) NS_SWIFT_UI_ACTOR
@interface LPLinkView : UIView
- (instancetype)initWithURL:(NSURL *)URL;
- (instancetype)initWithMetadata:(LPLinkMetadata *)metadata;
@property (nonatomic, copy) LPLinkMetadata *metadata;
@end
NS_ASSUME_NONNULL_END
