/* cerise: UIScreenshotService, which lets a scene offer a full-page PDF
   with its screenshots. Written from Apple's public UIKit documentation. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIWindowScene.h>
NS_ASSUME_NONNULL_BEGIN
@protocol UIScreenshotServiceDelegate;
UIKIT_EXTERN API_AVAILABLE(ios(13.0)) NS_SWIFT_UI_ACTOR
@interface UIScreenshotService : NSObject
@property (nonatomic, weak, nullable) id<UIScreenshotServiceDelegate> delegate;
@property (nonatomic, weak, readonly, nullable) UIWindowScene *windowScene;
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
@interface UIWindowScene (UIScreenshotService)
@property (nonatomic, readonly, nullable) UIScreenshotService *screenshotService API_AVAILABLE(ios(13.0));
@end
API_AVAILABLE(ios(13.0)) NS_SWIFT_UI_ACTOR
@protocol UIScreenshotServiceDelegate <NSObject>
@optional
- (void)screenshotService:(UIScreenshotService *)screenshotService generatePDFRepresentationWithCompletion:(void (^)(NSData *_Nullable PDFData, NSInteger indexOfCurrentPage, CGRect rectInCurrentPage))completionHandler;
@end
NS_ASSUME_NONNULL_END
