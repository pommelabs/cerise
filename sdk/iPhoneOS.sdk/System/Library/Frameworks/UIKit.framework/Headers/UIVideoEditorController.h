/* cerise: UIVideoEditorController, the system view controller for
 * trimming a movie and saving it again, and its delegate.
 *
 * Written from Apple's public UIKit documentation
 * (developer.apple.com/documentation/uikit/uivideoeditorcontroller).
 */
#import <UIKit/UINavigationController.h>
#import <UIKit/UIImagePickerController.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UIVideoEditorControllerDelegate;
@interface UIVideoEditorController : UINavigationController
+ (BOOL)canEditVideoAtPath:(NSString *)videoPath;
@property (nullable, nonatomic, weak) id<UINavigationControllerDelegate, UIVideoEditorControllerDelegate> delegate;
@property (nonatomic, copy) NSString *videoPath;
@property (nonatomic) NSTimeInterval videoMaximumDuration;
@property (nonatomic) UIImagePickerControllerQualityType videoQuality;
@end
@protocol UIVideoEditorControllerDelegate <NSObject>
@optional
- (void)videoEditorController:(UIVideoEditorController *)editor didSaveEditedVideoToPath:(NSString *)editedVideoPath;
- (void)videoEditorController:(UIVideoEditorController *)editor didFailWithError:(NSError *)error;
- (void)videoEditorControllerDidCancel:(UIVideoEditorController *)editor;
@end
NS_ASSUME_NONNULL_END
