/* cerise: EAGLDrawable, the surface a context renders into (a CAEAGLLayer). */
#import <Foundation/Foundation.h>
#import <OpenGLES/EAGL.h>
NS_ASSUME_NONNULL_BEGIN
EAGL_EXTERN NSString *const kEAGLDrawablePropertyRetainedBacking;
EAGL_EXTERN NSString *const kEAGLDrawablePropertyColorFormat;
EAGL_EXTERN NSString *const kEAGLColorFormatRGBA8;
EAGL_EXTERN NSString *const kEAGLColorFormatRGB565;
EAGL_EXTERN NSString *const kEAGLColorFormatSRGBA8 API_AVAILABLE(ios(7.0));
@protocol EAGLDrawable
@property (nullable, copy) NSDictionary<NSString *, id> *drawableProperties;
@end
@interface EAGLContext (EAGLContextDrawableAdditions)
- (BOOL)renderbufferStorage:(NSUInteger)target fromDrawable:(nullable id<EAGLDrawable>)drawable;
- (BOOL)presentRenderbuffer:(NSUInteger)target;
@end
NS_ASSUME_NONNULL_END
