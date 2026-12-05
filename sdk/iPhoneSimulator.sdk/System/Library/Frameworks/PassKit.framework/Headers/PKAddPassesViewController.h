/* cerise: PKAddPassesViewController, the sheet that offers to add passes to
   Wallet. Written from Apple's public PassKit documentation. */
#import <UIKit/UIKit.h>
#import <PassKit/PKPass.h>
NS_ASSUME_NONNULL_BEGIN

@class PKAddPassesViewController;

API_AVAILABLE(ios(6.0))
@protocol PKAddPassesViewControllerDelegate <NSObject>
@optional
- (void)addPassesViewControllerDidFinish:(PKAddPassesViewController *)controller;
@end

API_AVAILABLE(ios(6.0)) NS_SWIFT_UI_ACTOR
@interface PKAddPassesViewController : UIViewController
- (nullable instancetype)initWithPass:(PKPass *)pass;
- (nullable instancetype)initWithPasses:(NSArray<PKPass *> *)passes API_AVAILABLE(ios(7.0));
+ (BOOL)canAddPasses API_AVAILABLE(ios(8.0));
@property (nonatomic, weak, nullable) id<PKAddPassesViewControllerDelegate> delegate;
@end

NS_ASSUME_NONNULL_END
