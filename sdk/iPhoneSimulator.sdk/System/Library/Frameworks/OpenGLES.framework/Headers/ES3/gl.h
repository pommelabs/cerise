/* cerise: OpenGL ES 3.0. A subset of the functions and constants,
   following the OpenGL ES 3.0 specification (Khronos Group). */
#ifndef __CERISE_ES3_GL__
#define __CERISE_ES3_GL__
#include <OpenGLES/ES3/gltypes.h>
#include <OpenGLES/OpenGLESAvailability.h>
#ifdef __cplusplus
#define GL_API extern "C" __attribute__((visibility("default")))
#else
#define GL_API extern __attribute__((visibility("default")))
#endif
#define GL_ES_VERSION_2_0 1
#define GL_ES_VERSION_3_0 1
#define GL_DEPTH_BUFFER_BIT 0x00000100
#define GL_STENCIL_BUFFER_BIT 0x00000400
#define GL_COLOR_BUFFER_BIT 0x00004000
#define GL_FALSE 0
#define GL_TRUE 1
#define GL_POINTS 0x0000
#define GL_LINES 0x0001
#define GL_TRIANGLES 0x0004
#define GL_TRIANGLE_STRIP 0x0005
#define GL_NO_ERROR 0
#define GL_TEXTURE_2D 0x0DE1
#define GL_BLEND 0x0BE2
#define GL_DEPTH_TEST 0x0B71
#define GL_CULL_FACE 0x0B44
#define GL_SCISSOR_TEST 0x0C11
#define GL_UNSIGNED_BYTE 0x1401
#define GL_UNSIGNED_SHORT 0x1403
#define GL_UNSIGNED_INT 0x1405
#define GL_FLOAT 0x1406
#define GL_RGBA 0x1908
#define GL_RGBA8 0x8058
#define GL_VENDOR 0x1F00
#define GL_RENDERER 0x1F01
#define GL_VERSION 0x1F02
#define GL_EXTENSIONS 0x1F03
#define GL_ARRAY_BUFFER 0x8892
#define GL_ELEMENT_ARRAY_BUFFER 0x8893
#define GL_STATIC_DRAW 0x88E4
#define GL_DYNAMIC_DRAW 0x88E8
#define GL_FRAGMENT_SHADER 0x8B30
#define GL_VERTEX_SHADER 0x8B31
#define GL_COMPILE_STATUS 0x8B81
#define GL_LINK_STATUS 0x8B82
#define GL_INFO_LOG_LENGTH 0x8B84
#define GL_FRAMEBUFFER 0x8D40
#define GL_RENDERBUFFER 0x8D41
#define GL_COLOR_ATTACHMENT0 0x8CE0
#define GL_DEPTH_ATTACHMENT 0x8D00
#define GL_STENCIL_ATTACHMENT 0x8D20
#define GL_FRAMEBUFFER_COMPLETE 0x8CD5
#define GL_NUM_EXTENSIONS 0x821D
GL_API void glActiveTexture(GLenum texture);
GL_API void glAttachShader(GLuint program, GLuint shader);
GL_API void glBeginTransformFeedback(GLenum primitiveMode) API_AVAILABLE(ios(7.0));
GL_API void glBindBuffer(GLenum target, GLuint buffer);
GL_API void glBindBufferBase(GLenum target, GLuint index, GLuint buffer) API_AVAILABLE(ios(7.0));
GL_API void glBindBufferRange(GLenum target, GLuint index, GLuint buffer, GLintptr offset, GLsizeiptr size) API_AVAILABLE(ios(7.0));
GL_API void glBindFramebuffer(GLenum target, GLuint framebuffer);
GL_API void glBindRenderbuffer(GLenum target, GLuint renderbuffer);
GL_API void glBindTexture(GLenum target, GLuint texture);
GL_API void glBindVertexArray(GLuint array) API_AVAILABLE(ios(7.0));
GL_API void glBlendColor(GLfloat red, GLfloat green, GLfloat blue, GLfloat alpha);
GL_API void glBlendEquation(GLenum mode);
GL_API void glBlendFunc(GLenum sfactor, GLenum dfactor);
GL_API void glBlendFuncSeparate(GLenum srcRGB, GLenum dstRGB, GLenum srcAlpha, GLenum dstAlpha);
GL_API void glBlitFramebuffer(GLint srcX0, GLint srcY0, GLint srcX1, GLint srcY1, GLint dstX0, GLint dstY0, GLint dstX1, GLint dstY1, GLbitfield mask, GLenum filter) API_AVAILABLE(ios(7.0));
GL_API void glBufferData(GLenum target, GLsizeiptr size, const GLvoid *data, GLenum usage);
GL_API void glBufferSubData(GLenum target, GLintptr offset, GLsizeiptr size, const GLvoid *data);
GL_API GLenum glCheckFramebufferStatus(GLenum target);
GL_API void glClear(GLbitfield mask);
GL_API void glClearBufferfv(GLenum buffer, GLint drawbuffer, const GLfloat *value) API_AVAILABLE(ios(7.0));
GL_API void glClearColor(GLfloat red, GLfloat green, GLfloat blue, GLfloat alpha);
GL_API void glClearDepthf(GLfloat depth);
GL_API void glClearStencil(GLint s);
GL_API GLenum glClientWaitSync(GLsync sync, GLbitfield flags, GLuint64 timeout) API_AVAILABLE(ios(7.0));
GL_API void glColorMask(GLboolean red, GLboolean green, GLboolean blue, GLboolean alpha);
GL_API void glCompileShader(GLuint shader);
GL_API void glCompressedTexImage2D(GLenum target, GLint level, GLenum internalformat, GLsizei width, GLsizei height, GLint border, GLsizei imageSize, const GLvoid *data);
GL_API void glCompressedTexImage3D(GLenum target, GLint level, GLenum internalformat, GLsizei width, GLsizei height, GLsizei depth, GLint border, GLsizei imageSize, const GLvoid *data) API_AVAILABLE(ios(7.0));
GL_API void glCompressedTexSubImage3D(GLenum target, GLint level, GLint xoffset, GLint yoffset, GLint zoffset, GLsizei width, GLsizei height, GLsizei depth, GLenum format, GLsizei imageSize, const GLvoid *data) API_AVAILABLE(ios(7.0));
GL_API void glCopyBufferSubData(GLenum readTarget, GLenum writeTarget, GLintptr readOffset, GLintptr writeOffset, GLsizeiptr size) API_AVAILABLE(ios(7.0));
GL_API GLuint glCreateProgram(void);
GL_API GLuint glCreateShader(GLenum type);
GL_API void glCullFace(GLenum mode);
GL_API void glDeleteBuffers(GLsizei n, const GLuint *buffers);
GL_API void glDeleteFramebuffers(GLsizei n, const GLuint *framebuffers);
GL_API void glDeleteProgram(GLuint program);
GL_API void glDeleteQueries(GLsizei n, const GLuint *ids) API_AVAILABLE(ios(7.0));
GL_API void glDeleteRenderbuffers(GLsizei n, const GLuint *renderbuffers);
GL_API void glDeleteShader(GLuint shader);
GL_API void glDeleteSync(GLsync sync) API_AVAILABLE(ios(7.0));
GL_API void glDeleteTextures(GLsizei n, const GLuint *textures);
GL_API void glDeleteVertexArrays(GLsizei n, const GLuint *arrays) API_AVAILABLE(ios(7.0));
GL_API void glDepthFunc(GLenum func);
GL_API void glDepthMask(GLboolean flag);
GL_API void glDisable(GLenum cap);
GL_API void glDisableVertexAttribArray(GLuint index);
GL_API void glDrawArrays(GLenum mode, GLint first, GLsizei count);
GL_API void glDrawArraysInstanced(GLenum mode, GLint first, GLsizei count, GLsizei instancecount) API_AVAILABLE(ios(7.0));
GL_API void glDrawBuffers(GLsizei n, const GLenum *bufs) API_AVAILABLE(ios(7.0));
GL_API void glDrawElements(GLenum mode, GLsizei count, GLenum type, const GLvoid *indices);
GL_API void glDrawElementsInstanced(GLenum mode, GLsizei count, GLenum type, const GLvoid *indices, GLsizei instancecount) API_AVAILABLE(ios(7.0));
GL_API void glEnable(GLenum cap);
GL_API void glEnableVertexAttribArray(GLuint index);
GL_API void glEndTransformFeedback(void) API_AVAILABLE(ios(7.0));
GL_API GLsync glFenceSync(GLenum condition, GLbitfield flags) API_AVAILABLE(ios(7.0));
GL_API void glFinish(void);
GL_API void glFlush(void);
GL_API void glFramebufferRenderbuffer(GLenum target, GLenum attachment, GLenum renderbuffertarget, GLuint renderbuffer);
GL_API void glFramebufferTexture2D(GLenum target, GLenum attachment, GLenum textarget, GLuint texture, GLint level);
GL_API void glFramebufferTextureLayer(GLenum target, GLenum attachment, GLuint texture, GLint level, GLint layer) API_AVAILABLE(ios(7.0));
GL_API void glFrontFace(GLenum mode);
GL_API void glGenBuffers(GLsizei n, GLuint *buffers);
GL_API void glGenFramebuffers(GLsizei n, GLuint *framebuffers);
GL_API void glGenQueries(GLsizei n, GLuint *ids) API_AVAILABLE(ios(7.0));
GL_API void glGenRenderbuffers(GLsizei n, GLuint *renderbuffers);
GL_API void glGenTextures(GLsizei n, GLuint *textures);
GL_API void glGenVertexArrays(GLsizei n, GLuint *arrays) API_AVAILABLE(ios(7.0));
GL_API void glGenerateMipmap(GLenum target);
GL_API GLenum glGetError(void);
GL_API void glGetFloatv(GLenum pname, GLfloat *params);
GL_API void glGetInteger64v(GLenum pname, GLint64 *params) API_AVAILABLE(ios(7.0));
GL_API void glGetIntegerv(GLenum pname, GLint *params);
GL_API void glGetProgramBinary(GLuint program, GLsizei bufSize, GLsizei *length, GLenum *binaryFormat, GLvoid *binary) API_AVAILABLE(ios(7.0));
GL_API void glGetProgramInfoLog(GLuint program, GLsizei bufsize, GLsizei *length, GLchar *infolog);
GL_API void glGetProgramiv(GLuint program, GLenum pname, GLint *params);
GL_API void glGetShaderInfoLog(GLuint shader, GLsizei bufsize, GLsizei *length, GLchar *infolog);
GL_API void glGetShaderiv(GLuint shader, GLenum pname, GLint *params);
GL_API const GLubyte *glGetString(GLenum name);
GL_API const GLubyte *glGetStringi(GLenum name, GLuint index) API_AVAILABLE(ios(7.0));
GL_API void glGetSynciv(GLsync sync, GLenum pname, GLsizei bufSize, GLsizei *length, GLint *values) API_AVAILABLE(ios(7.0));
GL_API GLuint glGetUniformBlockIndex(GLuint program, const GLchar *uniformBlockName) API_AVAILABLE(ios(7.0));
GL_API GLint glGetUniformLocation(GLuint program, const GLchar *name);
GL_API void glLinkProgram(GLuint program);
GL_API GLvoid *glMapBufferRange(GLenum target, GLintptr offset, GLsizeiptr length, GLbitfield access) API_AVAILABLE(ios(7.0));
GL_API void glPixelStorei(GLenum pname, GLint param);
GL_API void glProgramBinary(GLuint program, GLenum binaryFormat, const GLvoid *binary, GLsizei length) API_AVAILABLE(ios(7.0));
GL_API void glReadBuffer(GLenum mode) API_AVAILABLE(ios(7.0));
GL_API void glReadPixels(GLint x, GLint y, GLsizei width, GLsizei height, GLenum format, GLenum type, GLvoid *pixels);
GL_API void glRenderbufferStorage(GLenum target, GLenum internalformat, GLsizei width, GLsizei height);
GL_API void glRenderbufferStorageMultisample(GLenum target, GLsizei samples, GLenum internalformat, GLsizei width, GLsizei height) API_AVAILABLE(ios(7.0));
GL_API void glScissor(GLint x, GLint y, GLsizei width, GLsizei height);
GL_API void glShaderSource(GLuint shader, GLsizei count, const GLchar *const *string, const GLint *length);
GL_API void glStencilFunc(GLenum func, GLint ref, GLuint mask);
GL_API void glStencilMask(GLuint mask);
GL_API void glStencilOp(GLenum fail, GLenum zfail, GLenum zpass);
GL_API void glTexImage2D(GLenum target, GLint level, GLint internalformat, GLsizei width, GLsizei height, GLint border, GLenum format, GLenum type, const GLvoid *pixels);
GL_API void glTexImage3D(GLenum target, GLint level, GLint internalformat, GLsizei width, GLsizei height, GLsizei depth, GLint border, GLenum format, GLenum type, const GLvoid *pixels) API_AVAILABLE(ios(7.0));
GL_API void glTexParameterf(GLenum target, GLenum pname, GLfloat param);
GL_API void glTexParameteri(GLenum target, GLenum pname, GLint param);
GL_API void glTexStorage2D(GLenum target, GLsizei levels, GLenum internalformat, GLsizei width, GLsizei height) API_AVAILABLE(ios(7.0));
GL_API void glTexSubImage2D(GLenum target, GLint level, GLint xoffset, GLint yoffset, GLsizei width, GLsizei height, GLenum format, GLenum type, const GLvoid *pixels);
GL_API void glTexSubImage3D(GLenum target, GLint level, GLint xoffset, GLint yoffset, GLint zoffset, GLsizei width, GLsizei height, GLsizei depth, GLenum format, GLenum type, const GLvoid *pixels) API_AVAILABLE(ios(7.0));
GL_API void glTransformFeedbackVaryings(GLuint program, GLsizei count, const GLchar *const *varyings, GLenum bufferMode) API_AVAILABLE(ios(7.0));
GL_API void glUniform1f(GLint location, GLfloat x);
GL_API void glUniform1i(GLint location, GLint x);
GL_API void glUniform1iv(GLint location, GLsizei count, const GLint *v);
GL_API void glUniform1ui(GLint location, GLuint v0) API_AVAILABLE(ios(7.0));
GL_API void glUniform1uiv(GLint location, GLsizei count, const GLuint *value) API_AVAILABLE(ios(7.0));
GL_API void glUniform2f(GLint location, GLfloat x, GLfloat y);
GL_API void glUniform2fv(GLint location, GLsizei count, const GLfloat *v);
GL_API void glUniform2iv(GLint location, GLsizei count, const GLint *v);
GL_API void glUniform3fv(GLint location, GLsizei count, const GLfloat *v);
GL_API void glUniform4f(GLint location, GLfloat x, GLfloat y, GLfloat z, GLfloat w);
GL_API void glUniform4fv(GLint location, GLsizei count, const GLfloat *v);
GL_API void glUniformBlockBinding(GLuint program, GLuint uniformBlockIndex, GLuint uniformBlockBinding) API_AVAILABLE(ios(7.0));
GL_API void glUniformMatrix3fv(GLint location, GLsizei count, GLboolean transpose, const GLfloat *value);
GL_API void glUniformMatrix4fv(GLint location, GLsizei count, GLboolean transpose, const GLfloat *value);
GL_API GLboolean glUnmapBuffer(GLenum target) API_AVAILABLE(ios(7.0));
GL_API void glUseProgram(GLuint program);
GL_API void glVertexAttrib4f(GLuint indx, GLfloat x, GLfloat y, GLfloat z, GLfloat w);
GL_API void glVertexAttribDivisor(GLuint index, GLuint divisor) API_AVAILABLE(ios(7.0));
GL_API void glVertexAttribI4ui(GLuint index, GLuint x, GLuint y, GLuint z, GLuint w) API_AVAILABLE(ios(7.0));
GL_API void glVertexAttribIPointer(GLuint index, GLint size, GLenum type, GLsizei stride, const GLvoid *pointer) API_AVAILABLE(ios(7.0));
GL_API void glVertexAttribPointer(GLuint indx, GLint size, GLenum type, GLboolean normalized, GLsizei stride, const GLvoid *ptr);
GL_API void glViewport(GLint x, GLint y, GLsizei width, GLsizei height);
#endif
