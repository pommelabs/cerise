// Imports only UIKit and uses Core Image types, as SDWebImage's public
// headers do (UIImage+Transform.h, SDImageTransformer.h).
#import <UIKit/UIKit.h>

@interface FilterHolder : NSObject
@property (nonatomic, strong) CIFilter *filter;
@end

@implementation FilterHolder
@end

UIImage *HelloTint(UIImage *image, UIColor *color) {
  CIImage *ciImage = image.CIImage;
  if (!ciImage) return image;
  CIImage *tint = [CIImage imageWithColor:[[CIColor alloc] initWithColor:color]];
  return [UIImage imageWithCIImage:[tint imageByCroppingToRect:ciImage.extent]
                             scale:image.scale
                       orientation:image.imageOrientation];
}
