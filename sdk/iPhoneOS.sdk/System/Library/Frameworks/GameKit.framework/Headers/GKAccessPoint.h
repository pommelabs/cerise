/* cerise: GKAccessPoint, the Game Center button games show in a corner. */
#import <GameKit/GKGameCenterViewController.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(NSInteger, GKAccessPointLocation) {
    GKAccessPointLocationTopLeading,
    GKAccessPointLocationTopTrailing,
    GKAccessPointLocationBottomLeading,
    GKAccessPointLocationBottomTrailing,
} API_AVAILABLE(ios(14.0));

API_AVAILABLE(ios(14.0))
@interface GKAccessPoint : NSObject
@property (class, nonatomic, readonly) GKAccessPoint *shared;
@property (nonatomic, assign, getter=isActive) BOOL active;
@property (nonatomic, readonly) BOOL isPresentingGameCenter;
@property (nonatomic, assign) BOOL showHighlights;
@property (nonatomic, assign) GKAccessPointLocation location;
@property (nonatomic, readonly) CGRect frameInScreenCoordinates;
- (void)triggerAccessPointWithHandler:(void (^)(void))handler;
- (void)triggerAccessPointWithState:(GKGameCenterViewControllerState)state handler:(void (^)(void))handler;
@end
NS_ASSUME_NONNULL_END
