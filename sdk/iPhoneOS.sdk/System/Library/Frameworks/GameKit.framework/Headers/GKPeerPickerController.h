/* cerise: GKPeerPickerController, iPhone OS 3's interface for finding a
 * nearby peer, and its delegate (deprecated since iOS 7).
 *
 * Written from Apple's public GameKit documentation
 * (developer.apple.com/documentation/gamekit/gkpeerpickercontroller).
 */
#import <GameKit/GKSession.h>
NS_ASSUME_NONNULL_BEGIN
@protocol GKPeerPickerControllerDelegate;
typedef NS_OPTIONS(NSUInteger, GKPeerPickerConnectionType) {
	GKPeerPickerConnectionTypeOnline = 1 << 0,
	GKPeerPickerConnectionTypeNearby = 1 << 1,
} API_DEPRECATED("Use MultipeerConnectivity", ios(3.0, 7.0));
API_DEPRECATED("Use MCBrowserViewController from the MultipeerConnectivity framework instead", ios(3.0, 7.0))
@interface GKPeerPickerController : NSObject
@property (nonatomic, assign) GKPeerPickerConnectionType connectionTypesMask;
@property (nonatomic, assign, nullable) id<GKPeerPickerControllerDelegate> delegate;
- (void)show;
- (void)dismiss;
@property (nonatomic, readonly, getter=isVisible) BOOL visible;
@end
API_DEPRECATED("Use MCBrowserViewControllerDelegate from the MultipeerConnectivity framework instead", ios(3.0, 7.0))
@protocol GKPeerPickerControllerDelegate <NSObject>
@optional
- (void)peerPickerController:(GKPeerPickerController *)picker didSelectConnectionType:(GKPeerPickerConnectionType)type;
- (GKSession *)peerPickerController:(GKPeerPickerController *)picker sessionForConnectionType:(GKPeerPickerConnectionType)type;
- (void)peerPickerController:(GKPeerPickerController *)picker didConnectPeer:(NSString *)peerID toSession:(GKSession *)session;
- (void)peerPickerControllerDidCancel:(GKPeerPickerController *)picker;
@end
NS_ASSUME_NONNULL_END
