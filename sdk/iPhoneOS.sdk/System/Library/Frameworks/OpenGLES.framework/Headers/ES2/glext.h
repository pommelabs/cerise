/* cerise: OpenGL ES extensions. A subset: the OES framebuffer object
   functions (Khronos OES_framebuffer_object), which iOS exports. */
#ifndef __CERISE_ES2_GLEXT__
#define __CERISE_ES2_GLEXT__
#include <OpenGLES/ES3/gl.h>
#define GL_FRAMEBUFFER_OES 0x8D40
#define GL_RENDERBUFFER_OES 0x8D41
#define GL_COLOR_ATTACHMENT0_OES 0x8CE0
#define GL_FRAMEBUFFER_COMPLETE_OES 0x8CD5
#define GL_RENDERBUFFER_WIDTH_OES 0x8D42
#define GL_RENDERBUFFER_HEIGHT_OES 0x8D43
GL_API void glBindFramebufferOES(GLenum target, GLuint framebuffer);
GL_API void glBindRenderbufferOES(GLenum target, GLuint renderbuffer);
GL_API GLenum glCheckFramebufferStatusOES(GLenum target);
GL_API void glDeleteFramebuffersOES(GLsizei n, const GLuint *framebuffers);
GL_API void glDeleteRenderbuffersOES(GLsizei n, const GLuint *renderbuffers);
GL_API void glFramebufferRenderbufferOES(GLenum target, GLenum attachment, GLenum renderbuffertarget, GLuint renderbuffer);
GL_API void glGenFramebuffersOES(GLsizei n, GLuint *framebuffers);
GL_API void glGenRenderbuffersOES(GLsizei n, GLuint *renderbuffers);
GL_API void glGetRenderbufferParameterivOES(GLenum target, GLenum pname, GLint *params);
GL_API void glRenderbufferStorageOES(GLenum target, GLenum internalformat, GLsizei width, GLsizei height);
#endif
