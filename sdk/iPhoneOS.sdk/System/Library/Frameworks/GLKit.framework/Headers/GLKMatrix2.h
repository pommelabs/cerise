/* cerise: GLKMatrix2 functions. Written from Apple's GLKit documentation.
   Matrices are column-major: element m<column><row> is m[column * N + row]. */
#ifndef __GLK_MATRIX_2_H
#define __GLK_MATRIX_2_H
#include <stddef.h>
#include <stdbool.h>
#include <math.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#include <GLKit/GLKVector2.h>
#ifdef __cplusplus
extern "C" {
#endif
GLK_EXTERN const GLKMatrix2 GLKMatrix2Identity API_AVAILABLE(ios(5.0));
GLK_INLINE GLKMatrix2 GLKMatrix2Make(float m00, float m01, float m10, float m11) { GLKMatrix2 m = { { m00, m01, m10, m11 } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2MakeAndTranspose(float m00, float m01, float m10, float m11) { GLKMatrix2 m = { { m00, m10, m01, m11 } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2MakeWithArray(float values[4]) { GLKMatrix2 m = { { values[0], values[1], values[2], values[3] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2MakeWithArrayAndTranspose(float values[4]) { GLKMatrix2 m = { { values[0], values[2], values[1], values[3] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2MakeWithRows(GLKVector2 row0, GLKVector2 row1) { GLKMatrix2 m = { { row0.v[0], row1.v[0], row0.v[1], row1.v[1] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2MakeWithColumns(GLKVector2 column0, GLKVector2 column1) { GLKMatrix2 m = { { column0.v[0], column0.v[1], column1.v[0], column1.v[1] } }; return m; }
GLK_INLINE GLKVector2 GLKMatrix2GetRow(GLKMatrix2 matrix, int row) { GLKVector2 v = { { matrix.m[0+row], matrix.m[2+row] } }; return v; }
GLK_INLINE GLKVector2 GLKMatrix2GetColumn(GLKMatrix2 matrix, int column) { GLKVector2 v = { { matrix.m[column*2+0], matrix.m[column*2+1] } }; return v; }
GLK_INLINE GLKMatrix2 GLKMatrix2SetRow(GLKMatrix2 matrix, int row, GLKVector2 vector) { matrix.m[0+row] = vector.v[0]; matrix.m[2+row] = vector.v[1]; return matrix; }
GLK_INLINE GLKMatrix2 GLKMatrix2SetColumn(GLKMatrix2 matrix, int column, GLKVector2 vector) { matrix.m[column*2+0] = vector.v[0]; matrix.m[column*2+1] = vector.v[1]; return matrix; }
GLK_INLINE GLKMatrix2 GLKMatrix2Transpose(GLKMatrix2 matrix) { GLKMatrix2 m = { { matrix.m[0], matrix.m[2], matrix.m[1], matrix.m[3] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2Multiply(GLKMatrix2 matrixLeft, GLKMatrix2 matrixRight) { GLKMatrix2 m = { { matrixLeft.m[0] * matrixRight.m[0] + matrixLeft.m[2] * matrixRight.m[1], matrixLeft.m[1] * matrixRight.m[0] + matrixLeft.m[3] * matrixRight.m[1], matrixLeft.m[0] * matrixRight.m[2] + matrixLeft.m[2] * matrixRight.m[3], matrixLeft.m[1] * matrixRight.m[2] + matrixLeft.m[3] * matrixRight.m[3] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2Add(GLKMatrix2 matrixLeft, GLKMatrix2 matrixRight) { GLKMatrix2 m = { { matrixLeft.m[0] + matrixRight.m[0], matrixLeft.m[1] + matrixRight.m[1], matrixLeft.m[2] + matrixRight.m[2], matrixLeft.m[3] + matrixRight.m[3] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2Subtract(GLKMatrix2 matrixLeft, GLKMatrix2 matrixRight) { GLKMatrix2 m = { { matrixLeft.m[0] - matrixRight.m[0], matrixLeft.m[1] - matrixRight.m[1], matrixLeft.m[2] - matrixRight.m[2], matrixLeft.m[3] - matrixRight.m[3] } }; return m; }
GLK_INLINE GLKMatrix2 GLKMatrix2Scale(GLKMatrix2 matrix, float sx, float sy) { GLKMatrix2 m = { { matrix.m[0] * sx, matrix.m[1] * sx, matrix.m[2] * sy, matrix.m[3] * sy } }; return m; }
GLK_INLINE GLKVector2 GLKMatrix2MultiplyVector2(GLKMatrix2 matrixLeft, GLKVector2 vectorRight) { GLKVector2 v = { { matrixLeft.m[0] * vectorRight.v[0] + matrixLeft.m[2] * vectorRight.v[1], matrixLeft.m[1] * vectorRight.v[0] + matrixLeft.m[3] * vectorRight.v[1] } }; return v; }
#ifdef __cplusplus
}
#endif
#endif
