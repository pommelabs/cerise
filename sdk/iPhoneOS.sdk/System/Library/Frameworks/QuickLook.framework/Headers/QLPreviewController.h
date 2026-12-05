/* cerise: QLPreviewController, a view controller that previews files. */
#import <UIKit/UIKit.h>
#import <QuickLook/QLPreviewItem.h>
NS_ASSUME_NONNULL_BEGIN

@protocol QLPreviewControllerDataSource;
@protocol QLPreviewControllerDelegate;

API_AVAILABLE(ios(4.0))
@interface QLPreviewController : UIViewController
+ (BOOL)canPreviewItem:(id<QLPreviewItem>)item NS_SWIFT_NAME(canPreview(_:));
@property (nonatomic, weak, nullable) id<QLPreviewControllerDataSource> dataSource;
@property (nonatomic, weak, nullable) id<QLPreviewControllerDelegate> delegate;
@property (nonatomic, readonly, nullable) id<QLPreviewItem> currentPreviewItem;
@property NSInteger currentPreviewItemIndex;
- (void)reloadData;
- (void)refreshCurrentPreviewItem;
@end

NS_SWIFT_UI_ACTOR
@protocol QLPreviewControllerDataSource
@required
- (NSInteger)numberOfPreviewItemsInPreviewController:(QLPreviewController *)controller;
- (id<QLPreviewItem>)previewController:(QLPreviewController *)controller previewItemAtIndex:(NSInteger)index;
@end

NS_SWIFT_UI_ACTOR
@protocol QLPreviewControllerDelegate <NSObject>
@optional
- (void)previewControllerWillDismiss:(QLPreviewController *)controller;
- (void)previewControllerDidDismiss:(QLPreviewController *)controller;
@end

NS_ASSUME_NONNULL_END
