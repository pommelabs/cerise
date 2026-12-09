/* cerise: MPMediaPickerController, the system view controller for
 * choosing items from the device's media library, and its delegate.
 *
 * Written from Apple's public MediaPlayer documentation
 * (developer.apple.com/documentation/mediaplayer/mpmediapickercontroller).
 */
#import <UIKit/UIKit.h>
#import <MediaPlayer/MPMediaItemCollection.h>
NS_ASSUME_NONNULL_BEGIN
@protocol MPMediaPickerControllerDelegate;
@interface MPMediaPickerController : UIViewController
- (instancetype)initWithMediaTypes:(MPMediaType)mediaTypes NS_DESIGNATED_INITIALIZER;
@property (nonatomic, readonly) MPMediaType mediaTypes;
@property (nonatomic, weak, nullable) id<MPMediaPickerControllerDelegate> delegate;
@property (nonatomic) BOOL allowsPickingMultipleItems;
@property (nonatomic) BOOL showsCloudItems API_AVAILABLE(ios(6.0));
@property (nonatomic) BOOL showsItemsWithProtectedAssets API_AVAILABLE(ios(9.2));
@property (nonatomic, copy, nullable) NSString *prompt;
@end
@protocol MPMediaPickerControllerDelegate <NSObject>
@optional
- (void)mediaPicker:(MPMediaPickerController *)mediaPicker didPickMediaItems:(MPMediaItemCollection *)mediaItemCollection;
- (void)mediaPickerDidCancel:(MPMediaPickerController *)mediaPicker;
@end
NS_ASSUME_NONNULL_END
