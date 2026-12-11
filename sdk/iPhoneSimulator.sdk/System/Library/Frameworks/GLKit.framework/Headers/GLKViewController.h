/* cerise: GLKViewController, a view controller that redraws its GLKView
   on the display's refresh. Written from Apple's GLKit documentation. */
#import <UIKit/UIKit.h>
#import <GLKit/GLKitBase.h>
#import <GLKit/GLKView.h>
NS_ASSUME_NONNULL_BEGIN
@protocol GLKViewControllerDelegate;
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKViewController : UIViewController <NSCoding, GLKViewDelegate>
@property (nullable, nonatomic, assign) IBOutlet id <GLKViewControllerDelegate> delegate;
@property (nonatomic) NSInteger preferredFramesPerSecond;
@property (nonatomic, readonly) NSInteger framesPerSecond;
@property (nonatomic, getter=isPaused) BOOL paused;
@property (nonatomic, readonly) NSInteger framesDisplayed;
@property (nonatomic, readonly) NSTimeInterval timeSinceFirstResume;
@property (nonatomic, readonly) NSTimeInterval timeSinceLastResume;
@property (nonatomic, readonly) NSTimeInterval timeSinceLastUpdate;
@property (nonatomic, readonly) NSTimeInterval timeSinceLastDraw;
@property (nonatomic) BOOL pauseOnWillResignActive;
@property (nonatomic) BOOL resumeOnDidBecomeActive;
@end
API_AVAILABLE(ios(5.0))
@protocol GLKViewControllerDelegate <NSObject>
@required
- (void)glkViewControllerUpdate:(GLKViewController *)controller;
@optional
- (void)glkViewController:(GLKViewController *)controller willPause:(BOOL)pause;
@end
NS_ASSUME_NONNULL_END
