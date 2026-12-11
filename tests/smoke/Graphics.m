// OpenGL ES 1.1 and 2.0 through EAGL, and GLKit: the calls an iOS 5-era
// game makes.
#import <GLKit/GLKit.h>
#import <OpenGLES/ES1/glext.h>
#import <OpenGLES/ES2/glext.h>

@interface SmokeGLViewController : GLKViewController
@property (nonatomic, strong) GLKBaseEffect *effect;
@end

@implementation SmokeGLViewController
- (void)viewDidLoad {
  [super viewDidLoad];
  GLKView *view = (GLKView *)self.view;
  view.context = [[EAGLContext alloc] initWithAPI:kEAGLRenderingAPIOpenGLES2];
  view.drawableDepthFormat = GLKViewDrawableDepthFormat24;
  [EAGLContext setCurrentContext:view.context];
  self.preferredFramesPerSecond = 60;
  self.effect = [[GLKBaseEffect alloc] init];
  self.effect.light0.enabled = GL_TRUE;
  self.effect.light0.diffuseColor = GLKVector4Make(1.0f, 0.4f, 0.4f, 1.0f);
  NSError *error = nil;
  GLKTextureInfo *info = [GLKTextureLoader textureWithContentsOfFile:@"t.png"
      options:@{GLKTextureLoaderOriginBottomLeft: @YES} error:&error];
  self.effect.texture2d0.name = info.name;
}
- (void)update {
  float aspect = (float)fabs(self.view.bounds.size.width / self.view.bounds.size.height);
  self.effect.transform.projectionMatrix =
      GLKMatrix4MakePerspective(GLKMathDegreesToRadians(65.0f), aspect, 0.1f, 100.0f);
  GLKMatrix4 m = GLKMatrix4MakeTranslation(0.0f, 0.0f, -4.0f);
  m = GLKMatrix4Rotate(m, (float)self.timeSinceLastUpdate, 1.0f, 1.0f, 1.0f);
  self.effect.transform.modelviewMatrix = m;
  bool invertible;
  GLKMatrix3 n = GLKMatrix3InvertAndTranspose(GLKMatrix4GetMatrix3(m), &invertible);
  GLKQuaternion q = GLKQuaternionMakeWithMatrix4(m);
  NSLog(@"%@ %@", NSStringFromGLKMatrix3(n), NSStringFromGLKQuaternion(q));
}
- (void)glkView:(GLKView *)view drawInRect:(CGRect)rect {
  static const GLfloat quad[] = {-1, -1, 0, 0, 0, 1, 1, -1, 0, 0, 0, 1, -1, 1, 0, 0, 0, 1, 1, 1, 0, 0, 0, 1};
  glClearColor(0.65f, 0.65f, 0.65f, 1.0f);
  glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
  [self.effect prepareToDraw];
  glEnableVertexAttribArray(GLKVertexAttribPosition);
  glVertexAttribPointer(GLKVertexAttribPosition, 3, GL_FLOAT, GL_FALSE, 24, quad);
  glEnableVertexAttribArray(GLKVertexAttribNormal);
  glVertexAttribPointer(GLKVertexAttribNormal, 3, GL_FLOAT, GL_FALSE, 24, quad + 3);
  glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
}
@end

// OpenGL ES 1.1 into a CAEAGLLayer, without GLKit.
void SmokeDrawES1(CAEAGLLayer *layer) {
  EAGLContext *context = [[EAGLContext alloc] initWithAPI:kEAGLRenderingAPIOpenGLES1];
  [EAGLContext setCurrentContext:context];
  GLuint framebuffer, renderbuffer;
  glGenFramebuffersOES(1, &framebuffer);
  glBindFramebufferOES(GL_FRAMEBUFFER_OES, framebuffer);
  glGenRenderbuffersOES(1, &renderbuffer);
  glBindRenderbufferOES(GL_RENDERBUFFER_OES, renderbuffer);
  [context renderbufferStorage:GL_RENDERBUFFER_OES fromDrawable:layer];
  glFramebufferRenderbufferOES(GL_FRAMEBUFFER_OES, GL_COLOR_ATTACHMENT0_OES,
                               GL_RENDERBUFFER_OES, renderbuffer);
  static const GLfloat triangle[] = {0, 1, -1, -1, 1, -1};
  glMatrixMode(GL_PROJECTION);
  glLoadIdentity();
  glOrthof(-1, 1, -1, 1, -1, 1);
  glMatrixMode(GL_MODELVIEW);
  glRotatef(30, 0, 0, 1);
  glColor4f(1, 0, 0, 1);
  glEnableClientState(GL_VERTEX_ARRAY);
  glVertexPointer(2, GL_FLOAT, 0, triangle);
  glDrawArrays(GL_TRIANGLES, 0, 3);
  [context presentRenderbuffer:GL_RENDERBUFFER_OES];
}

// OpenGL ES 2.0 shaders.
GLuint SmokeProgram(void) {
  const char *vs = "attribute vec4 p; void main() { gl_Position = p; }";
  const char *fs = "precision mediump float; void main() { gl_FragColor = vec4(1.0); }";
  GLuint v = glCreateShader(GL_VERTEX_SHADER), f = glCreateShader(GL_FRAGMENT_SHADER);
  glShaderSource(v, 1, &vs, NULL);
  glCompileShader(v);
  glShaderSource(f, 1, &fs, NULL);
  glCompileShader(f);
  GLuint program = glCreateProgram();
  glAttachShader(program, v);
  glAttachShader(program, f);
  glBindAttribLocation(program, 0, "p");
  glLinkProgram(program);
  GLuint vao;
  glGenVertexArraysOES(1, &vao);
  glBindVertexArrayOES(vao);
  return program;
}
