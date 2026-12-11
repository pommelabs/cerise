/* cerise: GLKView, a view that draws with OpenGL ES. Written from Apple's
   GLKit documentation. */
#import <UIKit/UIKit.h>
#import <OpenGLES/EAGL.h>
#import <OpenGLES/ES2/gl.h>
#import <GLKit/GLKitBase.h>
NS_ASSUME_NONNULL_BEGIN
typedef NS_ENUM(GLint, GLKViewDrawableColorFormat) {
    GLKViewDrawableColorFormatRGBA8888 = 0,
    GLKViewDrawableColorFormatRGB565,
    GLKViewDrawableColorFormatSRGBA8888,
};
typedef NS_ENUM(GLint, GLKViewDrawableDepthFormat) {
    GLKViewDrawableDepthFormatNone = 0,
    GLKViewDrawableDepthFormat16,
    GLKViewDrawableDepthFormat24,
};
typedef NS_ENUM(GLint, GLKViewDrawableStencilFormat) {
    GLKViewDrawableStencilFormatNone = 0,
    GLKViewDrawableStencilFormat8,
};
typedef NS_ENUM(GLint, GLKViewDrawableMultisample) {
    GLKViewDrawableMultisampleNone = 0,
    GLKViewDrawableMultisample4X,
};
@protocol GLKViewDelegate;
GLK_EXTERN API_AVAILABLE(ios(5.0))
@interface GLKView : UIView <NSCoding>
- (instancetype)initWithFrame:(CGRect)frame context:(EAGLContext *)context;
@property (nullable, nonatomic, assign) IBOutlet id <GLKViewDelegate> delegate;
@property (nonatomic, retain) EAGLContext *context;
@property (nonatomic, readonly) NSInteger drawableWidth;
@property (nonatomic, readonly) NSInteger drawableHeight;
@property (nonatomic) GLKViewDrawableColorFormat drawableColorFormat;
@property (nonatomic) GLKViewDrawableDepthFormat drawableDepthFormat;
@property (nonatomic) GLKViewDrawableStencilFormat drawableStencilFormat;
@property (nonatomic) GLKViewDrawableMultisample drawableMultisample;
- (void)bindDrawable;
- (void)deleteDrawable;
@property (readonly, strong) UIImage *snapshot;
@property (nonatomic) BOOL enableSetNeedsDisplay;
- (void)display;
@end
API_AVAILABLE(ios(5.0))
@protocol GLKViewDelegate <NSObject>
@required
- (void)glkView:(GLKView *)view drawInRect:(CGRect)rect;
@end
NS_ASSUME_NONNULL_END
