/* cerise: GLKQuaternion functions. Written from Apple's GLKit
   documentation. A quaternion is x, y, z (the vector part) and w. */
#ifndef __GLK_QUATERNION_H
#define __GLK_QUATERNION_H
#include <stddef.h>
#include <math.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#include <GLKit/GLKVector3.h>
#include <GLKit/GLKVector4.h>
#ifdef __cplusplus
extern "C" {
#endif
GLK_EXTERN const GLKQuaternion GLKQuaternionIdentity API_AVAILABLE(ios(5.0));
GLK_INLINE GLKQuaternion GLKQuaternionMake(float x, float y, float z, float w) { GLKQuaternion q = { .q = { x, y, z, w } }; return q; }
GLK_INLINE GLKQuaternion GLKQuaternionMakeWithVector3(GLKVector3 vector, float scalar) { return GLKQuaternionMake(vector.v[0], vector.v[1], vector.v[2], scalar); }
GLK_INLINE GLKQuaternion GLKQuaternionMakeWithArray(float values[4]) { return GLKQuaternionMake(values[0], values[1], values[2], values[3]); }
GLK_INLINE GLKQuaternion GLKQuaternionMakeWithAngleAndAxis(float radians, float x, float y, float z) {
    float s = sinf(radians / 2.0f);
    return GLKQuaternionMake(s * x, s * y, s * z, cosf(radians / 2.0f));
}
GLK_INLINE GLKQuaternion GLKQuaternionMakeWithAngleAndVector3Axis(float radians, GLKVector3 axisVector) { return GLKQuaternionMakeWithAngleAndAxis(radians, axisVector.v[0], axisVector.v[1], axisVector.v[2]); }
GLK_EXTERN GLKQuaternion GLKQuaternionMakeWithMatrix3(GLKMatrix3 matrix) API_AVAILABLE(ios(5.0));
GLK_EXTERN GLKQuaternion GLKQuaternionMakeWithMatrix4(GLKMatrix4 matrix) API_AVAILABLE(ios(5.0));
GLK_EXTERN float GLKQuaternionAngle(GLKQuaternion quaternion) API_AVAILABLE(ios(5.0));
GLK_EXTERN GLKVector3 GLKQuaternionAxis(GLKQuaternion quaternion) API_AVAILABLE(ios(5.0));
GLK_INLINE GLKQuaternion GLKQuaternionAdd(GLKQuaternion quaternionLeft, GLKQuaternion quaternionRight) {
    return GLKQuaternionMake(quaternionLeft.q[0] + quaternionRight.q[0], quaternionLeft.q[1] + quaternionRight.q[1], quaternionLeft.q[2] + quaternionRight.q[2], quaternionLeft.q[3] + quaternionRight.q[3]);
}
GLK_INLINE GLKQuaternion GLKQuaternionSubtract(GLKQuaternion quaternionLeft, GLKQuaternion quaternionRight) {
    return GLKQuaternionMake(quaternionLeft.q[0] - quaternionRight.q[0], quaternionLeft.q[1] - quaternionRight.q[1], quaternionLeft.q[2] - quaternionRight.q[2], quaternionLeft.q[3] - quaternionRight.q[3]);
}
GLK_INLINE GLKQuaternion GLKQuaternionMultiply(GLKQuaternion quaternionLeft, GLKQuaternion quaternionRight) {
    const float *a = quaternionLeft.q, *b = quaternionRight.q;
    return GLKQuaternionMake(a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
                             a[3] * b[1] + a[1] * b[3] + a[2] * b[0] - a[0] * b[2],
                             a[3] * b[2] + a[2] * b[3] + a[0] * b[1] - a[1] * b[0],
                             a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2]);
}
GLK_INLINE float GLKQuaternionLength(GLKQuaternion quaternion) {
    const float *q = quaternion.q;
    return sqrtf(q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]);
}
GLK_INLINE GLKQuaternion GLKQuaternionConjugate(GLKQuaternion quaternion) { return GLKQuaternionMake(-quaternion.q[0], -quaternion.q[1], -quaternion.q[2], quaternion.q[3]); }
GLK_INLINE GLKQuaternion GLKQuaternionInvert(GLKQuaternion quaternion) {
    const float *q = quaternion.q;
    float scale = 1.0f / (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]);
    return GLKQuaternionMake(-q[0] * scale, -q[1] * scale, -q[2] * scale, q[3] * scale);
}
GLK_INLINE GLKQuaternion GLKQuaternionNormalize(GLKQuaternion quaternion) {
    float scale = 1.0f / GLKQuaternionLength(quaternion);
    return GLKQuaternionMake(quaternion.q[0] * scale, quaternion.q[1] * scale, quaternion.q[2] * scale, quaternion.q[3] * scale);
}
GLK_INLINE GLKVector3 GLKQuaternionRotateVector3(GLKQuaternion quaternion, GLKVector3 vector) {
    GLKQuaternion v = GLKQuaternionMake(vector.v[0], vector.v[1], vector.v[2], 0.0f);
    v = GLKQuaternionMultiply(GLKQuaternionMultiply(quaternion, v), GLKQuaternionInvert(quaternion));
    return GLKVector3Make(v.q[0], v.q[1], v.q[2]);
}
GLK_INLINE GLKVector4 GLKQuaternionRotateVector4(GLKQuaternion quaternion, GLKVector4 vector) {
    GLKQuaternion v = GLKQuaternionMake(vector.v[0], vector.v[1], vector.v[2], 0.0f);
    v = GLKQuaternionMultiply(GLKQuaternionMultiply(quaternion, v), GLKQuaternionInvert(quaternion));
    return GLKVector4Make(v.q[0], v.q[1], v.q[2], vector.v[3]);
}
GLK_EXTERN GLKQuaternion GLKQuaternionSlerp(GLKQuaternion quaternionStart, GLKQuaternion quaternionEnd, float t) API_AVAILABLE(ios(5.0));
GLK_EXTERN void GLKQuaternionRotateVector3Array(GLKQuaternion quaternion, GLKVector3 * __nonnull vectors, size_t vectorCount) API_AVAILABLE(ios(5.0));
GLK_EXTERN void GLKQuaternionRotateVector4Array(GLKQuaternion quaternion, GLKVector4 * __nonnull vectors, size_t vectorCount) API_AVAILABLE(ios(5.0));
#ifdef __cplusplus
}
#endif
#endif
