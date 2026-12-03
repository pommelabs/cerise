/* cerise: OpenGLES umbrella. A subset: EAGL contexts and drawables, and the
 * OpenGL ES 3.0 and OES framebuffer functions that renderers such as
 * Godot's compatibility renderer call.
 *
 * EAGL is written from Apple's public OpenGL ES documentation
 * (developer.apple.com/documentation/opengles). The GL functions follow the
 * OpenGL ES 3.0 specification published by the Khronos Group.
 */
#import <OpenGLES/OpenGLESAvailability.h>
#import <OpenGLES/EAGL.h>
#import <OpenGLES/EAGLDrawable.h>
#include <OpenGLES/ES3/gl.h>
#include <OpenGLES/ES2/glext.h>
