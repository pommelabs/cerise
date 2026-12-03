/* cerise: MPMediaItemArtwork, the artwork of the playing item, drawn at
   the sizes the system asks for. */
#import <Foundation/Foundation.h>
#import <CoreGraphics/CoreGraphics.h>
#import <MediaPlayer/MediaPlayerDefines.h>
NS_ASSUME_NONNULL_BEGIN
@class UIImage;
API_AVAILABLE(ios(3.0))
@interface MPMediaItemArtwork : NSObject
- (instancetype)initWithBoundsSize:(CGSize)boundsSize requestHandler:(UIImage *(^)(CGSize size))requestHandler NS_DESIGNATED_INITIALIZER API_AVAILABLE(ios(10.0));
- (nullable UIImage *)imageWithSize:(CGSize)size;
@property (nonatomic, readonly) CGRect bounds;
@property (nonatomic, readonly) CGRect imageCropRect API_DEPRECATED("No longer supported", ios(3.0, 10.0));
- (instancetype)initWithImage:(UIImage *)image API_DEPRECATED_WITH_REPLACEMENT("-initWithBoundsSize:requestHandler:", ios(5.0, 10.0));
- (instancetype)init NS_UNAVAILABLE;
+ (instancetype)new NS_UNAVAILABLE;
@end
NS_ASSUME_NONNULL_END
