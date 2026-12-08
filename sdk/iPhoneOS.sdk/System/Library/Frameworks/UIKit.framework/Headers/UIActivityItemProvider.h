/* cerise: UIActivityItemSource, which supplies share sheet items on
   demand, and UIActivityItemProvider, an operation that does the same. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
#import <UIKit/UIActivity.h>
NS_ASSUME_NONNULL_BEGIN
@class UIActivityViewController, UIImage;
NS_SWIFT_UI_ACTOR
@protocol UIActivityItemSource <NSObject>
@required
- (id)activityViewControllerPlaceholderItem:(UIActivityViewController *)activityViewController;
- (nullable id)activityViewController:(UIActivityViewController *)activityViewController itemForActivityType:(nullable UIActivityType)activityType;
@optional
- (NSString *)activityViewController:(UIActivityViewController *)activityViewController subjectForActivityType:(nullable UIActivityType)activityType;
- (NSString *)activityViewController:(UIActivityViewController *)activityViewController dataTypeIdentifierForActivityType:(nullable UIActivityType)activityType;
- (nullable UIImage *)activityViewController:(UIActivityViewController *)activityViewController thumbnailImageForActivityType:(nullable UIActivityType)activityType suggestedSize:(CGSize)size;
@end
UIKIT_EXTERN
API_AVAILABLE(ios(6.0))
@interface UIActivityItemProvider : NSOperation <UIActivityItemSource>
- (instancetype)init NS_UNAVAILABLE;
- (instancetype)initWithPlaceholderItem:(id)placeholderItem NS_DESIGNATED_INITIALIZER;
@property (nullable, nonatomic, strong, readonly) id placeholderItem;
@property (nullable, nonatomic, copy, readonly) UIActivityType activityType;
@property (nonnull, nonatomic, readonly) id item;
@end
NS_ASSUME_NONNULL_END
