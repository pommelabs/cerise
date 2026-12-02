/* cerise: CAEAGLLayer, a layer an OpenGL ES context renders into. Written
   from Apple's CAEAGLLayer documentation. */
#import <QuartzCore/CALayer.h>
#import <OpenGLES/EAGLDrawable.h>
NS_ASSUME_NONNULL_BEGIN
CA_EXTERN API_AVAILABLE(ios(2.0))
@interface CAEAGLLayer : CALayer <EAGLDrawable>
@property BOOL presentsWithTransaction API_AVAILABLE(ios(9.0));
@end
NS_ASSUME_NONNULL_END
