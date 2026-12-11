/* cerise: GLKMatrixStack, a stack of 4x4 matrices. Written from Apple's
   GLKit documentation. */
#ifndef __GLK_MATRIX_STACK_H
#define __GLK_MATRIX_STACK_H
#include <CoreFoundation/CoreFoundation.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct _GLKMatrixStack *GLKMatrixStackRef;
GLK_EXTERN GLKMatrixStackRef __nullable GLKMatrixStackCreate(CFAllocatorRef __nullable alloc) GLK_API_AVAILABLE;
GLK_EXTERN CFTypeID GLKMatrixStackGetTypeID(void) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackPush(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackPop(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN int GLKMatrixStackSize(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackLoadMatrix4(GLKMatrixStackRef __nonnull stack, GLKMatrix4 matrix) GLK_API_AVAILABLE;
GLK_EXTERN GLKMatrix4 GLKMatrixStackGetMatrix4(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN GLKMatrix3 GLKMatrixStackGetMatrix3(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN GLKMatrix2 GLKMatrixStackGetMatrix2(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN GLKMatrix4 GLKMatrixStackGetMatrix4Inverse(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN GLKMatrix4 GLKMatrixStackGetMatrix4InverseTranspose(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN GLKMatrix3 GLKMatrixStackGetMatrix3Inverse(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN GLKMatrix3 GLKMatrixStackGetMatrix3InverseTranspose(GLKMatrixStackRef __nonnull stack) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackMultiplyMatrix4(GLKMatrixStackRef __nonnull stack, GLKMatrix4 matrix) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackMultiplyMatrixStack(GLKMatrixStackRef __nonnull stackLeft, GLKMatrixStackRef __nonnull stackRight) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackTranslate(GLKMatrixStackRef __nonnull stack, float tx, float ty, float tz) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackTranslateWithVector3(GLKMatrixStackRef __nonnull stack, GLKVector3 translationVector) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackTranslateWithVector4(GLKMatrixStackRef __nonnull stack, GLKVector4 translationVector) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackScale(GLKMatrixStackRef __nonnull stack, float sx, float sy, float sz) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackScaleWithVector3(GLKMatrixStackRef __nonnull stack, GLKVector3 scaleVector) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackScaleWithVector4(GLKMatrixStackRef __nonnull stack, GLKVector4 scaleVector) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackRotate(GLKMatrixStackRef __nonnull stack, float radians, float x, float y, float z) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackRotateWithVector3(GLKMatrixStackRef __nonnull stack, float radians, GLKVector3 axisVector) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackRotateWithVector4(GLKMatrixStackRef __nonnull stack, float radians, GLKVector4 axisVector) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackRotateX(GLKMatrixStackRef __nonnull stack, float radians) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackRotateY(GLKMatrixStackRef __nonnull stack, float radians) GLK_API_AVAILABLE;
GLK_EXTERN void GLKMatrixStackRotateZ(GLKMatrixStackRef __nonnull stack, float radians) GLK_API_AVAILABLE;
#ifdef __cplusplus
}
#endif
#endif
