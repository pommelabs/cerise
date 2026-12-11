/* cerise: GLKVector2 functions. Written from Apple's GLKit documentation. */
#ifndef __GLK_VECTOR_2_H
#define __GLK_VECTOR_2_H
#include <stdbool.h>
#include <math.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#ifdef __cplusplus
extern "C" {
#endif
GLK_INLINE GLKVector2 GLKVector2Make(float x, float y) { GLKVector2 r = { { x, y } }; return r; }
GLK_INLINE GLKVector2 GLKVector2MakeWithArray(float values[2]) { GLKVector2 r = { { values[0], values[1] } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Negate(GLKVector2 vector) { GLKVector2 r = { { -vector.v[0], -vector.v[1] } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Add(GLKVector2 vectorLeft, GLKVector2 vectorRight) { GLKVector2 r = { { vectorLeft.v[0] + vectorRight.v[0], vectorLeft.v[1] + vectorRight.v[1] } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Subtract(GLKVector2 vectorLeft, GLKVector2 vectorRight) { GLKVector2 r = { { vectorLeft.v[0] - vectorRight.v[0], vectorLeft.v[1] - vectorRight.v[1] } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Multiply(GLKVector2 vectorLeft, GLKVector2 vectorRight) { GLKVector2 r = { { vectorLeft.v[0] * vectorRight.v[0], vectorLeft.v[1] * vectorRight.v[1] } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Divide(GLKVector2 vectorLeft, GLKVector2 vectorRight) { GLKVector2 r = { { vectorLeft.v[0] / vectorRight.v[0], vectorLeft.v[1] / vectorRight.v[1] } }; return r; }
GLK_INLINE GLKVector2 GLKVector2AddScalar(GLKVector2 vector, float value) { GLKVector2 r = { { vector.v[0] + value, vector.v[1] + value } }; return r; }
GLK_INLINE GLKVector2 GLKVector2SubtractScalar(GLKVector2 vector, float value) { GLKVector2 r = { { vector.v[0] - value, vector.v[1] - value } }; return r; }
GLK_INLINE GLKVector2 GLKVector2MultiplyScalar(GLKVector2 vector, float value) { GLKVector2 r = { { vector.v[0] * value, vector.v[1] * value } }; return r; }
GLK_INLINE GLKVector2 GLKVector2DivideScalar(GLKVector2 vector, float value) { GLKVector2 r = { { vector.v[0] / value, vector.v[1] / value } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Maximum(GLKVector2 vectorLeft, GLKVector2 vectorRight) { GLKVector2 r = { { (vectorLeft.v[0] > vectorRight.v[0] ? vectorLeft.v[0] : vectorRight.v[0]), (vectorLeft.v[1] > vectorRight.v[1] ? vectorLeft.v[1] : vectorRight.v[1]) } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Minimum(GLKVector2 vectorLeft, GLKVector2 vectorRight) { GLKVector2 r = { { (vectorLeft.v[0] < vectorRight.v[0] ? vectorLeft.v[0] : vectorRight.v[0]), (vectorLeft.v[1] < vectorRight.v[1] ? vectorLeft.v[1] : vectorRight.v[1]) } }; return r; }
GLK_INLINE bool GLKVector2AllEqualToVector(GLKVector2 vectorLeft, GLKVector2 vectorRight) { return vectorLeft.v[0] == vectorRight.v[0] && vectorLeft.v[1] == vectorRight.v[1]; }
GLK_INLINE bool GLKVector2AllEqualToScalar(GLKVector2 vector, float value) { return vector.v[0] == value && vector.v[1] == value; }
GLK_INLINE bool GLKVector2AllGreaterThanVector(GLKVector2 vectorLeft, GLKVector2 vectorRight) { return vectorLeft.v[0] > vectorRight.v[0] && vectorLeft.v[1] > vectorRight.v[1]; }
GLK_INLINE bool GLKVector2AllGreaterThanScalar(GLKVector2 vector, float value) { return vector.v[0] > value && vector.v[1] > value; }
GLK_INLINE bool GLKVector2AllGreaterThanOrEqualToVector(GLKVector2 vectorLeft, GLKVector2 vectorRight) { return vectorLeft.v[0] >= vectorRight.v[0] && vectorLeft.v[1] >= vectorRight.v[1]; }
GLK_INLINE bool GLKVector2AllGreaterThanOrEqualToScalar(GLKVector2 vector, float value) { return vector.v[0] >= value && vector.v[1] >= value; }
GLK_INLINE float GLKVector2DotProduct(GLKVector2 vectorLeft, GLKVector2 vectorRight) { return vectorLeft.v[0] * vectorRight.v[0] + vectorLeft.v[1] * vectorRight.v[1]; }
GLK_INLINE float GLKVector2Length(GLKVector2 vector) { return sqrtf(vector.v[0] * vector.v[0] + vector.v[1] * vector.v[1]); }
GLK_INLINE float GLKVector2Distance(GLKVector2 vectorStart, GLKVector2 vectorEnd) { return GLKVector2Length(GLKVector2Subtract(vectorEnd, vectorStart)); }
GLK_INLINE GLKVector2 GLKVector2Normalize(GLKVector2 vector) { float scale = 1.0f / GLKVector2Length(vector); return GLKVector2MultiplyScalar(vector, scale); }
GLK_INLINE GLKVector2 GLKVector2Lerp(GLKVector2 vectorStart, GLKVector2 vectorEnd, float t) { GLKVector2 r = { { vectorStart.v[0] + (vectorEnd.v[0] - vectorStart.v[0]) * t, vectorStart.v[1] + (vectorEnd.v[1] - vectorStart.v[1]) * t } }; return r; }
GLK_INLINE GLKVector2 GLKVector2Project(GLKVector2 vectorToProject, GLKVector2 projectionVector) { float scale = GLKVector2DotProduct(projectionVector, vectorToProject) / GLKVector2DotProduct(projectionVector, projectionVector); return GLKVector2MultiplyScalar(projectionVector, scale); }
#ifdef __cplusplus
}
#endif
#endif
