/* cerise: GLKMatrix3 functions. Written from Apple's GLKit documentation.
   Matrices are column-major: element m<column><row> is m[column * N + row]. */
#ifndef __GLK_MATRIX_3_H
#define __GLK_MATRIX_3_H
#include <stddef.h>
#include <stdbool.h>
#include <math.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#include <GLKit/GLKVector2.h>
#include <GLKit/GLKVector3.h>
#include <GLKit/GLKMatrix2.h>
#include <GLKit/GLKVector4.h>
#include <GLKit/GLKQuaternion.h>
#ifdef __cplusplus
extern "C" {
#endif
GLK_EXTERN const GLKMatrix3 GLKMatrix3Identity API_AVAILABLE(ios(5.0));
GLK_INLINE GLKMatrix3 GLKMatrix3Make(float m00, float m01, float m02, float m10, float m11, float m12, float m20, float m21, float m22) { GLKMatrix3 m = { { m00, m01, m02, m10, m11, m12, m20, m21, m22 } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeAndTranspose(float m00, float m01, float m02, float m10, float m11, float m12, float m20, float m21, float m22) { GLKMatrix3 m = { { m00, m10, m20, m01, m11, m21, m02, m12, m22 } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeWithArray(float values[9]) { GLKMatrix3 m = { { values[0], values[1], values[2], values[3], values[4], values[5], values[6], values[7], values[8] } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeWithArrayAndTranspose(float values[9]) { GLKMatrix3 m = { { values[0], values[3], values[6], values[1], values[4], values[7], values[2], values[5], values[8] } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeWithRows(GLKVector3 row0, GLKVector3 row1, GLKVector3 row2) { GLKMatrix3 m = { { row0.v[0], row1.v[0], row2.v[0], row0.v[1], row1.v[1], row2.v[1], row0.v[2], row1.v[2], row2.v[2] } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeWithColumns(GLKVector3 column0, GLKVector3 column1, GLKVector3 column2) { GLKMatrix3 m = { { column0.v[0], column0.v[1], column0.v[2], column1.v[0], column1.v[1], column1.v[2], column2.v[0], column2.v[1], column2.v[2] } }; return m; }
GLK_INLINE GLKVector3 GLKMatrix3GetRow(GLKMatrix3 matrix, int row) { GLKVector3 v = { { matrix.m[0+row], matrix.m[3+row], matrix.m[6+row] } }; return v; }
GLK_INLINE GLKVector3 GLKMatrix3GetColumn(GLKMatrix3 matrix, int column) { GLKVector3 v = { { matrix.m[column*3+0], matrix.m[column*3+1], matrix.m[column*3+2] } }; return v; }
GLK_INLINE GLKMatrix3 GLKMatrix3SetRow(GLKMatrix3 matrix, int row, GLKVector3 vector) { matrix.m[0+row] = vector.v[0]; matrix.m[3+row] = vector.v[1]; matrix.m[6+row] = vector.v[2]; return matrix; }
GLK_INLINE GLKMatrix3 GLKMatrix3SetColumn(GLKMatrix3 matrix, int column, GLKVector3 vector) { matrix.m[column*3+0] = vector.v[0]; matrix.m[column*3+1] = vector.v[1]; matrix.m[column*3+2] = vector.v[2]; return matrix; }
GLK_INLINE GLKMatrix3 GLKMatrix3Transpose(GLKMatrix3 matrix) { GLKMatrix3 m = { { matrix.m[0], matrix.m[3], matrix.m[6], matrix.m[1], matrix.m[4], matrix.m[7], matrix.m[2], matrix.m[5], matrix.m[8] } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3Multiply(GLKMatrix3 matrixLeft, GLKMatrix3 matrixRight) { GLKMatrix3 m = { { matrixLeft.m[0] * matrixRight.m[0] + matrixLeft.m[3] * matrixRight.m[1] + matrixLeft.m[6] * matrixRight.m[2], matrixLeft.m[1] * matrixRight.m[0] + matrixLeft.m[4] * matrixRight.m[1] + matrixLeft.m[7] * matrixRight.m[2], matrixLeft.m[2] * matrixRight.m[0] + matrixLeft.m[5] * matrixRight.m[1] + matrixLeft.m[8] * matrixRight.m[2], matrixLeft.m[0] * matrixRight.m[3] + matrixLeft.m[3] * matrixRight.m[4] + matrixLeft.m[6] * matrixRight.m[5], matrixLeft.m[1] * matrixRight.m[3] + matrixLeft.m[4] * matrixRight.m[4] + matrixLeft.m[7] * matrixRight.m[5], matrixLeft.m[2] * matrixRight.m[3] + matrixLeft.m[5] * matrixRight.m[4] + matrixLeft.m[8] * matrixRight.m[5], matrixLeft.m[0] * matrixRight.m[6] + matrixLeft.m[3] * matrixRight.m[7] + matrixLeft.m[6] * matrixRight.m[8], matrixLeft.m[1] * matrixRight.m[6] + matrixLeft.m[4] * matrixRight.m[7] + matrixLeft.m[7] * matrixRight.m[8], matrixLeft.m[2] * matrixRight.m[6] + matrixLeft.m[5] * matrixRight.m[7] + matrixLeft.m[8] * matrixRight.m[8] } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3Add(GLKMatrix3 matrixLeft, GLKMatrix3 matrixRight) { GLKMatrix3 m = { { matrixLeft.m[0] + matrixRight.m[0], matrixLeft.m[1] + matrixRight.m[1], matrixLeft.m[2] + matrixRight.m[2], matrixLeft.m[3] + matrixRight.m[3], matrixLeft.m[4] + matrixRight.m[4], matrixLeft.m[5] + matrixRight.m[5], matrixLeft.m[6] + matrixRight.m[6], matrixLeft.m[7] + matrixRight.m[7], matrixLeft.m[8] + matrixRight.m[8] } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3Subtract(GLKMatrix3 matrixLeft, GLKMatrix3 matrixRight) { GLKMatrix3 m = { { matrixLeft.m[0] - matrixRight.m[0], matrixLeft.m[1] - matrixRight.m[1], matrixLeft.m[2] - matrixRight.m[2], matrixLeft.m[3] - matrixRight.m[3], matrixLeft.m[4] - matrixRight.m[4], matrixLeft.m[5] - matrixRight.m[5], matrixLeft.m[6] - matrixRight.m[6], matrixLeft.m[7] - matrixRight.m[7], matrixLeft.m[8] - matrixRight.m[8] } }; return m; }
GLK_EXTERN GLKMatrix3 GLKMatrix3Invert(GLKMatrix3 matrix, bool * __nullable isInvertible) API_AVAILABLE(ios(5.0));
GLK_EXTERN GLKMatrix3 GLKMatrix3InvertAndTranspose(GLKMatrix3 matrix, bool * __nullable isInvertible) API_AVAILABLE(ios(5.0));
GLK_INLINE GLKMatrix3 GLKMatrix3MakeWithQuaternion(GLKQuaternion quaternion) {
    float len = sqrtf(quaternion.q[0] * quaternion.q[0] + quaternion.q[1] * quaternion.q[1] + quaternion.q[2] * quaternion.q[2] + quaternion.q[3] * quaternion.q[3]);
    float x = quaternion.q[0] / len, y = quaternion.q[1] / len, z = quaternion.q[2] / len, w = quaternion.q[3] / len;
    GLKMatrix3 m = { { 1.0f - 2.0f * (y * y + z * z), 2.0f * (x * y + z * w), 2.0f * (x * z - y * w),
                       2.0f * (x * y - z * w), 1.0f - 2.0f * (x * x + z * z), 2.0f * (y * z + x * w),
                       2.0f * (x * z + y * w), 2.0f * (y * z - x * w), 1.0f - 2.0f * (x * x + y * y) } };
    return m;
}
GLK_INLINE GLKMatrix3 GLKMatrix3MakeScale(float sx, float sy, float sz) { GLKMatrix3 m = { { sx, 0, 0, 0, sy, 0, 0, 0, sz } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeRotation(float radians, float x, float y, float z) {
    float len = sqrtf(x * x + y * y + z * z); x /= len; y /= len; z /= len;
    float c = cosf(radians), s = sinf(radians), t = 1.0f - c;
    GLKMatrix3 m = { { c + t * x * x, t * x * y + z * s, t * x * z - y * s,
                       t * x * y - z * s, c + t * y * y, t * y * z + x * s,
                       t * x * z + y * s, t * y * z - x * s, c + t * z * z } };
    return m;
}
GLK_INLINE GLKMatrix3 GLKMatrix3MakeXRotation(float radians) { float c = cosf(radians), s = sinf(radians); GLKMatrix3 m = { { 1, 0, 0, 0, c, s, 0, -s, c } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeYRotation(float radians) { float c = cosf(radians), s = sinf(radians); GLKMatrix3 m = { { c, 0, -s, 0, 1, 0, s, 0, c } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3MakeZRotation(float radians) { float c = cosf(radians), s = sinf(radians); GLKMatrix3 m = { { c, s, 0, -s, c, 0, 0, 0, 1 } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix3GetMatrix2(GLKMatrix3 matrix) { GLKMatrix2 m = { { matrix.m[0], matrix.m[1], matrix.m[3], matrix.m[4] } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3Scale(GLKMatrix3 matrix, float sx, float sy, float sz) { GLKMatrix3 m = { { matrix.m[0] * sx, matrix.m[1] * sx, matrix.m[2] * sx, matrix.m[3] * sy, matrix.m[4] * sy, matrix.m[5] * sy, matrix.m[6] * sz, matrix.m[7] * sz, matrix.m[8] * sz } }; return m; }
GLK_INLINE GLKMatrix3 GLKMatrix3ScaleWithVector3(GLKMatrix3 matrix, GLKVector3 scaleVector) { return GLKMatrix3Scale(matrix, scaleVector.v[0], scaleVector.v[1], scaleVector.v[2]); }
GLK_INLINE GLKMatrix3 GLKMatrix3ScaleWithVector4(GLKMatrix3 matrix, GLKVector4 scaleVector) { return GLKMatrix3Scale(matrix, scaleVector.v[0], scaleVector.v[1], scaleVector.v[2]); }
GLK_INLINE GLKMatrix3 GLKMatrix3Rotate(GLKMatrix3 matrix, float radians, float x, float y, float z) { return GLKMatrix3Multiply(matrix, GLKMatrix3MakeRotation(radians, x, y, z)); }
GLK_INLINE GLKMatrix3 GLKMatrix3RotateWithVector3(GLKMatrix3 matrix, float radians, GLKVector3 axisVector) { return GLKMatrix3Rotate(matrix, radians, axisVector.v[0], axisVector.v[1], axisVector.v[2]); }
GLK_INLINE GLKMatrix3 GLKMatrix3RotateWithVector4(GLKMatrix3 matrix, float radians, GLKVector4 axisVector) { return GLKMatrix3Rotate(matrix, radians, axisVector.v[0], axisVector.v[1], axisVector.v[2]); }
GLK_INLINE GLKMatrix3 GLKMatrix3RotateX(GLKMatrix3 matrix, float radians) { return GLKMatrix3Multiply(matrix, GLKMatrix3MakeXRotation(radians)); }
GLK_INLINE GLKMatrix3 GLKMatrix3RotateY(GLKMatrix3 matrix, float radians) { return GLKMatrix3Multiply(matrix, GLKMatrix3MakeYRotation(radians)); }
GLK_INLINE GLKMatrix3 GLKMatrix3RotateZ(GLKMatrix3 matrix, float radians) { return GLKMatrix3Multiply(matrix, GLKMatrix3MakeZRotation(radians)); }
GLK_INLINE GLKVector3 GLKMatrix3MultiplyVector3(GLKMatrix3 matrixLeft, GLKVector3 vectorRight) { GLKVector3 v = { { matrixLeft.m[0] * vectorRight.v[0] + matrixLeft.m[3] * vectorRight.v[1] + matrixLeft.m[6] * vectorRight.v[2], matrixLeft.m[1] * vectorRight.v[0] + matrixLeft.m[4] * vectorRight.v[1] + matrixLeft.m[7] * vectorRight.v[2], matrixLeft.m[2] * vectorRight.v[0] + matrixLeft.m[5] * vectorRight.v[1] + matrixLeft.m[8] * vectorRight.v[2] } }; return v; }
GLK_INLINE void GLKMatrix3MultiplyVector3Array(GLKMatrix3 matrix, GLKVector3 * __nonnull vectors, size_t vectorCount) { for (size_t i = 0; i < vectorCount; i++) vectors[i] = GLKMatrix3MultiplyVector3(matrix, vectors[i]); }
#ifdef __cplusplus
}
#endif
#endif
