/* cerise: GLKMatrix4 functions. Written from Apple's GLKit documentation.
   Matrices are column-major: element m<column><row> is m[column * N + row]. */
#ifndef __GLK_MATRIX_4_H
#define __GLK_MATRIX_4_H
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
#include <GLKit/GLKMatrix3.h>
#ifdef __cplusplus
extern "C" {
#endif
GLK_EXTERN const GLKMatrix4 GLKMatrix4Identity API_AVAILABLE(ios(5.0));
GLK_INLINE GLKMatrix4 GLKMatrix4Make(float m00, float m01, float m02, float m03, float m10, float m11, float m12, float m13, float m20, float m21, float m22, float m23, float m30, float m31, float m32, float m33) { GLKMatrix4 m = { { m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23, m30, m31, m32, m33 } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeAndTranspose(float m00, float m01, float m02, float m03, float m10, float m11, float m12, float m13, float m20, float m21, float m22, float m23, float m30, float m31, float m32, float m33) { GLKMatrix4 m = { { m00, m10, m20, m30, m01, m11, m21, m31, m02, m12, m22, m32, m03, m13, m23, m33 } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeWithArray(float values[16]) { GLKMatrix4 m = { { values[0], values[1], values[2], values[3], values[4], values[5], values[6], values[7], values[8], values[9], values[10], values[11], values[12], values[13], values[14], values[15] } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeWithArrayAndTranspose(float values[16]) { GLKMatrix4 m = { { values[0], values[4], values[8], values[12], values[1], values[5], values[9], values[13], values[2], values[6], values[10], values[14], values[3], values[7], values[11], values[15] } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeWithRows(GLKVector4 row0, GLKVector4 row1, GLKVector4 row2, GLKVector4 row3) { GLKMatrix4 m = { { row0.v[0], row1.v[0], row2.v[0], row3.v[0], row0.v[1], row1.v[1], row2.v[1], row3.v[1], row0.v[2], row1.v[2], row2.v[2], row3.v[2], row0.v[3], row1.v[3], row2.v[3], row3.v[3] } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeWithColumns(GLKVector4 column0, GLKVector4 column1, GLKVector4 column2, GLKVector4 column3) { GLKMatrix4 m = { { column0.v[0], column0.v[1], column0.v[2], column0.v[3], column1.v[0], column1.v[1], column1.v[2], column1.v[3], column2.v[0], column2.v[1], column2.v[2], column2.v[3], column3.v[0], column3.v[1], column3.v[2], column3.v[3] } }; return m; }
GLK_INLINE GLKVector4 GLKMatrix4GetRow(GLKMatrix4 matrix, int row) { GLKVector4 v = { { matrix.m[0+row], matrix.m[4+row], matrix.m[8+row], matrix.m[12+row] } }; return v; }
GLK_INLINE GLKVector4 GLKMatrix4GetColumn(GLKMatrix4 matrix, int column) { GLKVector4 v = { { matrix.m[column*4+0], matrix.m[column*4+1], matrix.m[column*4+2], matrix.m[column*4+3] } }; return v; }
GLK_INLINE GLKMatrix4 GLKMatrix4SetRow(GLKMatrix4 matrix, int row, GLKVector4 vector) { matrix.m[0+row] = vector.v[0]; matrix.m[4+row] = vector.v[1]; matrix.m[8+row] = vector.v[2]; matrix.m[12+row] = vector.v[3]; return matrix; }
GLK_INLINE GLKMatrix4 GLKMatrix4SetColumn(GLKMatrix4 matrix, int column, GLKVector4 vector) { matrix.m[column*4+0] = vector.v[0]; matrix.m[column*4+1] = vector.v[1]; matrix.m[column*4+2] = vector.v[2]; matrix.m[column*4+3] = vector.v[3]; return matrix; }
GLK_INLINE GLKMatrix4 GLKMatrix4Transpose(GLKMatrix4 matrix) { GLKMatrix4 m = { { matrix.m[0], matrix.m[4], matrix.m[8], matrix.m[12], matrix.m[1], matrix.m[5], matrix.m[9], matrix.m[13], matrix.m[2], matrix.m[6], matrix.m[10], matrix.m[14], matrix.m[3], matrix.m[7], matrix.m[11], matrix.m[15] } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4Multiply(GLKMatrix4 matrixLeft, GLKMatrix4 matrixRight) { GLKMatrix4 m = { { matrixLeft.m[0] * matrixRight.m[0] + matrixLeft.m[4] * matrixRight.m[1] + matrixLeft.m[8] * matrixRight.m[2] + matrixLeft.m[12] * matrixRight.m[3], matrixLeft.m[1] * matrixRight.m[0] + matrixLeft.m[5] * matrixRight.m[1] + matrixLeft.m[9] * matrixRight.m[2] + matrixLeft.m[13] * matrixRight.m[3], matrixLeft.m[2] * matrixRight.m[0] + matrixLeft.m[6] * matrixRight.m[1] + matrixLeft.m[10] * matrixRight.m[2] + matrixLeft.m[14] * matrixRight.m[3], matrixLeft.m[3] * matrixRight.m[0] + matrixLeft.m[7] * matrixRight.m[1] + matrixLeft.m[11] * matrixRight.m[2] + matrixLeft.m[15] * matrixRight.m[3], matrixLeft.m[0] * matrixRight.m[4] + matrixLeft.m[4] * matrixRight.m[5] + matrixLeft.m[8] * matrixRight.m[6] + matrixLeft.m[12] * matrixRight.m[7], matrixLeft.m[1] * matrixRight.m[4] + matrixLeft.m[5] * matrixRight.m[5] + matrixLeft.m[9] * matrixRight.m[6] + matrixLeft.m[13] * matrixRight.m[7], matrixLeft.m[2] * matrixRight.m[4] + matrixLeft.m[6] * matrixRight.m[5] + matrixLeft.m[10] * matrixRight.m[6] + matrixLeft.m[14] * matrixRight.m[7], matrixLeft.m[3] * matrixRight.m[4] + matrixLeft.m[7] * matrixRight.m[5] + matrixLeft.m[11] * matrixRight.m[6] + matrixLeft.m[15] * matrixRight.m[7], matrixLeft.m[0] * matrixRight.m[8] + matrixLeft.m[4] * matrixRight.m[9] + matrixLeft.m[8] * matrixRight.m[10] + matrixLeft.m[12] * matrixRight.m[11], matrixLeft.m[1] * matrixRight.m[8] + matrixLeft.m[5] * matrixRight.m[9] + matrixLeft.m[9] * matrixRight.m[10] + matrixLeft.m[13] * matrixRight.m[11], matrixLeft.m[2] * matrixRight.m[8] + matrixLeft.m[6] * matrixRight.m[9] + matrixLeft.m[10] * matrixRight.m[10] + matrixLeft.m[14] * matrixRight.m[11], matrixLeft.m[3] * matrixRight.m[8] + matrixLeft.m[7] * matrixRight.m[9] + matrixLeft.m[11] * matrixRight.m[10] + matrixLeft.m[15] * matrixRight.m[11], matrixLeft.m[0] * matrixRight.m[12] + matrixLeft.m[4] * matrixRight.m[13] + matrixLeft.m[8] * matrixRight.m[14] + matrixLeft.m[12] * matrixRight.m[15], matrixLeft.m[1] * matrixRight.m[12] + matrixLeft.m[5] * matrixRight.m[13] + matrixLeft.m[9] * matrixRight.m[14] + matrixLeft.m[13] * matrixRight.m[15], matrixLeft.m[2] * matrixRight.m[12] + matrixLeft.m[6] * matrixRight.m[13] + matrixLeft.m[10] * matrixRight.m[14] + matrixLeft.m[14] * matrixRight.m[15], matrixLeft.m[3] * matrixRight.m[12] + matrixLeft.m[7] * matrixRight.m[13] + matrixLeft.m[11] * matrixRight.m[14] + matrixLeft.m[15] * matrixRight.m[15] } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4Add(GLKMatrix4 matrixLeft, GLKMatrix4 matrixRight) { GLKMatrix4 m = { { matrixLeft.m[0] + matrixRight.m[0], matrixLeft.m[1] + matrixRight.m[1], matrixLeft.m[2] + matrixRight.m[2], matrixLeft.m[3] + matrixRight.m[3], matrixLeft.m[4] + matrixRight.m[4], matrixLeft.m[5] + matrixRight.m[5], matrixLeft.m[6] + matrixRight.m[6], matrixLeft.m[7] + matrixRight.m[7], matrixLeft.m[8] + matrixRight.m[8], matrixLeft.m[9] + matrixRight.m[9], matrixLeft.m[10] + matrixRight.m[10], matrixLeft.m[11] + matrixRight.m[11], matrixLeft.m[12] + matrixRight.m[12], matrixLeft.m[13] + matrixRight.m[13], matrixLeft.m[14] + matrixRight.m[14], matrixLeft.m[15] + matrixRight.m[15] } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4Subtract(GLKMatrix4 matrixLeft, GLKMatrix4 matrixRight) { GLKMatrix4 m = { { matrixLeft.m[0] - matrixRight.m[0], matrixLeft.m[1] - matrixRight.m[1], matrixLeft.m[2] - matrixRight.m[2], matrixLeft.m[3] - matrixRight.m[3], matrixLeft.m[4] - matrixRight.m[4], matrixLeft.m[5] - matrixRight.m[5], matrixLeft.m[6] - matrixRight.m[6], matrixLeft.m[7] - matrixRight.m[7], matrixLeft.m[8] - matrixRight.m[8], matrixLeft.m[9] - matrixRight.m[9], matrixLeft.m[10] - matrixRight.m[10], matrixLeft.m[11] - matrixRight.m[11], matrixLeft.m[12] - matrixRight.m[12], matrixLeft.m[13] - matrixRight.m[13], matrixLeft.m[14] - matrixRight.m[14], matrixLeft.m[15] - matrixRight.m[15] } }; return m; }
GLK_EXTERN GLKMatrix4 GLKMatrix4Invert(GLKMatrix4 matrix, bool * __nullable isInvertible) API_AVAILABLE(ios(5.0));
GLK_EXTERN GLKMatrix4 GLKMatrix4InvertAndTranspose(GLKMatrix4 matrix, bool * __nullable isInvertible) API_AVAILABLE(ios(5.0));
GLK_INLINE GLKMatrix4 GLKMatrix4MakeWithQuaternion(GLKQuaternion quaternion) {
    GLKMatrix3 r = GLKMatrix3MakeWithQuaternion(quaternion);
    GLKMatrix4 m = { { r.m[0], r.m[1], r.m[2], 0, r.m[3], r.m[4], r.m[5], 0, r.m[6], r.m[7], r.m[8], 0, 0, 0, 0, 1 } };
    return m;
}
GLK_INLINE GLKMatrix4 GLKMatrix4MakeTranslation(float tx, float ty, float tz) { GLKMatrix4 m = { { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, tx, ty, tz, 1 } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeScale(float sx, float sy, float sz) { GLKMatrix4 m = { { sx, 0, 0, 0, 0, sy, 0, 0, 0, 0, sz, 0, 0, 0, 0, 1 } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeRotation(float radians, float x, float y, float z) {
    GLKMatrix3 r = GLKMatrix3MakeRotation(radians, x, y, z);
    GLKMatrix4 m = { { r.m[0], r.m[1], r.m[2], 0, r.m[3], r.m[4], r.m[5], 0, r.m[6], r.m[7], r.m[8], 0, 0, 0, 0, 1 } };
    return m;
}
GLK_INLINE GLKMatrix4 GLKMatrix4MakeXRotation(float radians) { float c = cosf(radians), s = sinf(radians); GLKMatrix4 m = { { 1, 0, 0, 0, 0, c, s, 0, 0, -s, c, 0, 0, 0, 0, 1 } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeYRotation(float radians) { float c = cosf(radians), s = sinf(radians); GLKMatrix4 m = { { c, 0, -s, 0, 0, 1, 0, 0, s, 0, c, 0, 0, 0, 0, 1 } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakeZRotation(float radians) { float c = cosf(radians), s = sinf(radians); GLKMatrix4 m = { { c, s, 0, 0, -s, c, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4MakePerspective(float fovyRadians, float aspect, float nearZ, float farZ) {
    float cotan = 1.0f / tanf(fovyRadians / 2.0f);
    GLKMatrix4 m = { { cotan / aspect, 0, 0, 0, 0, cotan, 0, 0, 0, 0, (farZ + nearZ) / (nearZ - farZ), -1, 0, 0, (2.0f * farZ * nearZ) / (nearZ - farZ), 0 } };
    return m;
}
GLK_INLINE GLKMatrix4 GLKMatrix4MakeFrustum(float left, float right, float bottom, float top, float nearZ, float farZ) {
    float rl = right - left, tb = top - bottom, fn = farZ - nearZ;
    GLKMatrix4 m = { { 2.0f * nearZ / rl, 0, 0, 0, 0, 2.0f * nearZ / tb, 0, 0, (right + left) / rl, (top + bottom) / tb, -(farZ + nearZ) / fn, -1, 0, 0, -2.0f * farZ * nearZ / fn, 0 } };
    return m;
}
GLK_INLINE GLKMatrix4 GLKMatrix4MakeOrtho(float left, float right, float bottom, float top, float nearZ, float farZ) {
    float rl = right - left, tb = top - bottom, fn = farZ - nearZ;
    GLKMatrix4 m = { { 2.0f / rl, 0, 0, 0, 0, 2.0f / tb, 0, 0, 0, 0, -2.0f / fn, 0, -(right + left) / rl, -(top + bottom) / tb, -(farZ + nearZ) / fn, 1 } };
    return m;
}
GLK_INLINE GLKMatrix4 GLKMatrix4MakeLookAt(float eyeX, float eyeY, float eyeZ, float centerX, float centerY, float centerZ, float upX, float upY, float upZ) {
    GLKVector3 ev = { { eyeX, eyeY, eyeZ } };
    GLKVector3 cv = { { centerX, centerY, centerZ } };
    GLKVector3 uv = { { upX, upY, upZ } };
    GLKVector3 n = GLKVector3Normalize(GLKVector3Add(ev, GLKVector3Negate(cv)));
    GLKVector3 u = GLKVector3Normalize(GLKVector3CrossProduct(uv, n));
    GLKVector3 v = GLKVector3CrossProduct(n, u);
    GLKMatrix4 m = { { u.v[0], v.v[0], n.v[0], 0, u.v[1], v.v[1], n.v[1], 0, u.v[2], v.v[2], n.v[2], 0,
                       GLKVector3DotProduct(GLKVector3Negate(u), ev), GLKVector3DotProduct(GLKVector3Negate(v), ev), GLKVector3DotProduct(GLKVector3Negate(n), ev), 1 } };
    return m;
}
GLK_INLINE GLKMatrix3 GLKMatrix4GetMatrix3(GLKMatrix4 matrix) { GLKMatrix3 m = { { matrix.m[0], matrix.m[1], matrix.m[2], matrix.m[4], matrix.m[5], matrix.m[6], matrix.m[8], matrix.m[9], matrix.m[10] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix4GetMatrix2(GLKMatrix4 matrix) { GLKMatrix2 m = { { matrix.m[0], matrix.m[1], matrix.m[4], matrix.m[5] } }; return m; }
GLK_INLINE GLKMatrix4 GLKMatrix4Translate(GLKMatrix4 matrix, float tx, float ty, float tz) {
    GLKMatrix4 m = matrix;
    for (int r = 0; r < 4; r++) m.m[12 + r] = matrix.m[r] * tx + matrix.m[4 + r] * ty + matrix.m[8 + r] * tz + matrix.m[12 + r];
    return m;
}
GLK_INLINE GLKMatrix4 GLKMatrix4TranslateWithVector3(GLKMatrix4 matrix, GLKVector3 translationVector) { return GLKMatrix4Translate(matrix, translationVector.v[0], translationVector.v[1], translationVector.v[2]); }
GLK_INLINE GLKMatrix4 GLKMatrix4TranslateWithVector4(GLKMatrix4 matrix, GLKVector4 translationVector) { return GLKMatrix4Translate(matrix, translationVector.v[0], translationVector.v[1], translationVector.v[2]); }
GLK_INLINE GLKMatrix4 GLKMatrix4Scale(GLKMatrix4 matrix, float sx, float sy, float sz) {
    GLKMatrix4 m = matrix;
    for (int r = 0; r < 4; r++) { m.m[r] *= sx; m.m[4 + r] *= sy; m.m[8 + r] *= sz; }
    return m;
}
GLK_INLINE GLKMatrix4 GLKMatrix4ScaleWithVector3(GLKMatrix4 matrix, GLKVector3 scaleVector) { return GLKMatrix4Scale(matrix, scaleVector.v[0], scaleVector.v[1], scaleVector.v[2]); }
GLK_INLINE GLKMatrix4 GLKMatrix4ScaleWithVector4(GLKMatrix4 matrix, GLKVector4 scaleVector) { return GLKMatrix4Scale(matrix, scaleVector.v[0], scaleVector.v[1], scaleVector.v[2]); }
GLK_INLINE GLKMatrix4 GLKMatrix4Rotate(GLKMatrix4 matrix, float radians, float x, float y, float z) { return GLKMatrix4Multiply(matrix, GLKMatrix4MakeRotation(radians, x, y, z)); }
GLK_INLINE GLKMatrix4 GLKMatrix4RotateWithVector3(GLKMatrix4 matrix, float radians, GLKVector3 axisVector) { return GLKMatrix4Rotate(matrix, radians, axisVector.v[0], axisVector.v[1], axisVector.v[2]); }
GLK_INLINE GLKMatrix4 GLKMatrix4RotateWithVector4(GLKMatrix4 matrix, float radians, GLKVector4 axisVector) { return GLKMatrix4Rotate(matrix, radians, axisVector.v[0], axisVector.v[1], axisVector.v[2]); }
GLK_INLINE GLKMatrix4 GLKMatrix4RotateX(GLKMatrix4 matrix, float radians) { return GLKMatrix4Multiply(matrix, GLKMatrix4MakeXRotation(radians)); }
GLK_INLINE GLKMatrix4 GLKMatrix4RotateY(GLKMatrix4 matrix, float radians) { return GLKMatrix4Multiply(matrix, GLKMatrix4MakeYRotation(radians)); }
GLK_INLINE GLKMatrix4 GLKMatrix4RotateZ(GLKMatrix4 matrix, float radians) { return GLKMatrix4Multiply(matrix, GLKMatrix4MakeZRotation(radians)); }
GLK_INLINE GLKVector4 GLKMatrix4MultiplyVector4(GLKMatrix4 matrixLeft, GLKVector4 vectorRight) {
    GLKVector4 v;
    for (int r = 0; r < 4; r++) v.v[r] = matrixLeft.m[r] * vectorRight.v[0] + matrixLeft.m[4 + r] * vectorRight.v[1] + matrixLeft.m[8 + r] * vectorRight.v[2] + matrixLeft.m[12 + r] * vectorRight.v[3];
    return v;
}
GLK_INLINE GLKVector3 GLKMatrix4MultiplyVector3(GLKMatrix4 matrixLeft, GLKVector3 vectorRight) {
    GLKVector4 v = GLKMatrix4MultiplyVector4(matrixLeft, GLKVector4Make(vectorRight.v[0], vectorRight.v[1], vectorRight.v[2], 0.0f));
    return GLKVector3Make(v.v[0], v.v[1], v.v[2]);
}
GLK_INLINE GLKVector3 GLKMatrix4MultiplyVector3WithTranslation(GLKMatrix4 matrixLeft, GLKVector3 vectorRight) {
    GLKVector4 v = GLKMatrix4MultiplyVector4(matrixLeft, GLKVector4Make(vectorRight.v[0], vectorRight.v[1], vectorRight.v[2], 1.0f));
    return GLKVector3Make(v.v[0], v.v[1], v.v[2]);
}
GLK_INLINE GLKVector3 GLKMatrix4MultiplyAndProjectVector3(GLKMatrix4 matrixLeft, GLKVector3 vectorRight) {
    GLKVector4 v = GLKMatrix4MultiplyVector4(matrixLeft, GLKVector4Make(vectorRight.v[0], vectorRight.v[1], vectorRight.v[2], 1.0f));
    return GLKVector3MultiplyScalar(GLKVector3Make(v.v[0], v.v[1], v.v[2]), 1.0f / v.v[3]);
}
GLK_INLINE void GLKMatrix4MultiplyVector3Array(GLKMatrix4 matrix, GLKVector3 * __nonnull vectors, size_t vectorCount) { for (size_t i = 0; i < vectorCount; i++) vectors[i] = GLKMatrix4MultiplyVector3(matrix, vectors[i]); }
GLK_INLINE void GLKMatrix4MultiplyVector3ArrayWithTranslation(GLKMatrix4 matrix, GLKVector3 * __nonnull vectors, size_t vectorCount) { for (size_t i = 0; i < vectorCount; i++) vectors[i] = GLKMatrix4MultiplyVector3WithTranslation(matrix, vectors[i]); }
GLK_INLINE void GLKMatrix4MultiplyAndProjectVector3Array(GLKMatrix4 matrix, GLKVector3 * __nonnull vectors, size_t vectorCount) { for (size_t i = 0; i < vectorCount; i++) vectors[i] = GLKMatrix4MultiplyAndProjectVector3(matrix, vectors[i]); }
GLK_INLINE void GLKMatrix4MultiplyVector4Array(GLKMatrix4 matrix, GLKVector4 * __nonnull vectors, size_t vectorCount) { for (size_t i = 0; i < vectorCount; i++) vectors[i] = GLKMatrix4MultiplyVector4(matrix, vectors[i]); }
#ifdef __cplusplus
}
#endif
#endif
