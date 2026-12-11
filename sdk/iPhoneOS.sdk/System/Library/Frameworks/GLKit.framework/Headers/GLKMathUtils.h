/* cerise: GLKit math utilities. Written from Apple's GLKit
   documentation. */
#ifndef __GLK_MATH_UTILS_H
#define __GLK_MATH_UTILS_H
#include <math.h>
#include <stdbool.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#ifdef __OBJC__
#import <Foundation/Foundation.h>
#endif
#ifdef __cplusplus
extern "C" {
#endif
GLK_INLINE float GLKMathDegreesToRadians(float degrees) { return degrees * (float)(M_PI / 180.0); }
GLK_INLINE float GLKMathRadiansToDegrees(float radians) { return radians * (float)(180.0 / M_PI); }
GLK_EXTERN GLKVector3 GLKMathProject(GLKVector3 object, GLKMatrix4 model, GLKMatrix4 projection, int * __nonnull viewport) API_AVAILABLE(ios(5.0));
GLK_EXTERN GLKVector3 GLKMathUnproject(GLKVector3 window, GLKMatrix4 model, GLKMatrix4 projection, int * __nonnull viewport, bool * __nullable success) API_AVAILABLE(ios(5.0));
#ifdef __OBJC__
GLK_EXTERN NSString * __nonnull NSStringFromGLKMatrix2(GLKMatrix2 matrix) API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString * __nonnull NSStringFromGLKMatrix3(GLKMatrix3 matrix) API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString * __nonnull NSStringFromGLKMatrix4(GLKMatrix4 matrix) API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString * __nonnull NSStringFromGLKVector2(GLKVector2 vector) API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString * __nonnull NSStringFromGLKVector3(GLKVector3 vector) API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString * __nonnull NSStringFromGLKVector4(GLKVector4 vector) API_AVAILABLE(ios(5.0));
GLK_EXTERN NSString * __nonnull NSStringFromGLKQuaternion(GLKQuaternion quaternion) API_AVAILABLE(ios(5.0));
#endif
#ifdef __cplusplus
}
#endif
#endif
