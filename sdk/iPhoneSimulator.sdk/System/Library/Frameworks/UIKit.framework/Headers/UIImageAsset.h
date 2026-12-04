/* cerise: UIImageAsset, a group of images for different trait
   collections. Written from Apple's UIKit documentation. */
#import <Foundation/Foundation.h>
#import <UIKit/UIKitDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage, UITraitCollection, UIImageConfiguration;

UIKIT_EXTERN API_AVAILABLE(ios(8.0))
@interface UIImageAsset : NSObject <NSSecureCoding>
- (instancetype)init NS_DESIGNATED_INITIALIZER;
- (nullable instancetype)initWithCoder:(NSCoder *)coder NS_DESIGNATED_INITIALIZER;
- (UIImage *)imageWithTraitCollection:(UITraitCollection *)traitCollection;
- (void)registerImage:(UIImage *)image withTraitCollection:(UITraitCollection *)traitCollection;
- (void)unregisterImageWithTraitCollection:(UITraitCollection *)traitCollection;
- (UIImage *)imageWithConfiguration:(UIImageConfiguration *)configuration API_AVAILABLE(ios(13.0));
- (void)registerImage:(UIImage *)image withConfiguration:(UIImageConfiguration *)configuration API_AVAILABLE(ios(13.0));
- (void)unregisterImageWithConfiguration:(UIImageConfiguration *)configuration API_AVAILABLE(ios(13.0));
@end
NS_ASSUME_NONNULL_END
