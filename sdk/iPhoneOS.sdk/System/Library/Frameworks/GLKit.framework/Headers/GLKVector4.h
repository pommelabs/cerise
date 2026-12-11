/* cerise: GLKVector4 functions. Written from Apple's GLKit documentation. */
#ifndef __GLK_VECTOR_4_H
#define __GLK_VECTOR_4_H
#include <stdbool.h>
#include <math.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#include <GLKit/GLKVector3.h>
#ifdef __cplusplus
extern "C" {
#endif
GLK_INLINE GLKVector4 GLKVector4Make(float x, float y, float z, float w) { GLKVector4 r = { { x, y, z, w } }; return r; }
GLK_INLINE GLKVector4 GLKVector4MakeWithArray(float values[4]) { GLKVector4 r = { { values[0], values[1], values[2], values[3] } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Negate(GLKVector4 vector) { GLKVector4 r = { { -vector.v[0], -vector.v[1], -vector.v[2], -vector.v[3] } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Add(GLKVector4 vectorLeft, GLKVector4 vectorRight) { GLKVector4 r = { { vectorLeft.v[0] + vectorRight.v[0], vectorLeft.v[1] + vectorRight.v[1], vectorLeft.v[2] + vectorRight.v[2], vectorLeft.v[3] + vectorRight.v[3] } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Subtract(GLKVector4 vectorLeft, GLKVector4 vectorRight) { GLKVector4 r = { { vectorLeft.v[0] - vectorRight.v[0], vectorLeft.v[1] - vectorRight.v[1], vectorLeft.v[2] - vectorRight.v[2], vectorLeft.v[3] - vectorRight.v[3] } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Multiply(GLKVector4 vectorLeft, GLKVector4 vectorRight) { GLKVector4 r = { { vectorLeft.v[0] * vectorRight.v[0], vectorLeft.v[1] * vectorRight.v[1], vectorLeft.v[2] * vectorRight.v[2], vectorLeft.v[3] * vectorRight.v[3] } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Divide(GLKVector4 vectorLeft, GLKVector4 vectorRight) { GLKVector4 r = { { vectorLeft.v[0] / vectorRight.v[0], vectorLeft.v[1] / vectorRight.v[1], vectorLeft.v[2] / vectorRight.v[2], vectorLeft.v[3] / vectorRight.v[3] } }; return r; }
GLK_INLINE GLKVector4 GLKVector4AddScalar(GLKVector4 vector, float value) { GLKVector4 r = { { vector.v[0] + value, vector.v[1] + value, vector.v[2] + value, vector.v[3] + value } }; return r; }
GLK_INLINE GLKVector4 GLKVector4SubtractScalar(GLKVector4 vector, float value) { GLKVector4 r = { { vector.v[0] - value, vector.v[1] - value, vector.v[2] - value, vector.v[3] - value } }; return r; }
GLK_INLINE GLKVector4 GLKVector4MultiplyScalar(GLKVector4 vector, float value) { GLKVector4 r = { { vector.v[0] * value, vector.v[1] * value, vector.v[2] * value, vector.v[3] * value } }; return r; }
GLK_INLINE GLKVector4 GLKVector4DivideScalar(GLKVector4 vector, float value) { GLKVector4 r = { { vector.v[0] / value, vector.v[1] / value, vector.v[2] / value, vector.v[3] / value } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Maximum(GLKVector4 vectorLeft, GLKVector4 vectorRight) { GLKVector4 r = { { (vectorLeft.v[0] > vectorRight.v[0] ? vectorLeft.v[0] : vectorRight.v[0]), (vectorLeft.v[1] > vectorRight.v[1] ? vectorLeft.v[1] : vectorRight.v[1]), (vectorLeft.v[2] > vectorRight.v[2] ? vectorLeft.v[2] : vectorRight.v[2]), (vectorLeft.v[3] > vectorRight.v[3] ? vectorLeft.v[3] : vectorRight.v[3]) } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Minimum(GLKVector4 vectorLeft, GLKVector4 vectorRight) { GLKVector4 r = { { (vectorLeft.v[0] < vectorRight.v[0] ? vectorLeft.v[0] : vectorRight.v[0]), (vectorLeft.v[1] < vectorRight.v[1] ? vectorLeft.v[1] : vectorRight.v[1]), (vectorLeft.v[2] < vectorRight.v[2] ? vectorLeft.v[2] : vectorRight.v[2]), (vectorLeft.v[3] < vectorRight.v[3] ? vectorLeft.v[3] : vectorRight.v[3]) } }; return r; }
GLK_INLINE bool GLKVector4AllEqualToVector(GLKVector4 vectorLeft, GLKVector4 vectorRight) { return vectorLeft.v[0] == vectorRight.v[0] && vectorLeft.v[1] == vectorRight.v[1] && vectorLeft.v[2] == vectorRight.v[2] && vectorLeft.v[3] == vectorRight.v[3]; }
GLK_INLINE bool GLKVector4AllEqualToScalar(GLKVector4 vector, float value) { return vector.v[0] == value && vector.v[1] == value && vector.v[2] == value && vector.v[3] == value; }
GLK_INLINE bool GLKVector4AllGreaterThanVector(GLKVector4 vectorLeft, GLKVector4 vectorRight) { return vectorLeft.v[0] > vectorRight.v[0] && vectorLeft.v[1] > vectorRight.v[1] && vectorLeft.v[2] > vectorRight.v[2] && vectorLeft.v[3] > vectorRight.v[3]; }
GLK_INLINE bool GLKVector4AllGreaterThanScalar(GLKVector4 vector, float value) { return vector.v[0] > value && vector.v[1] > value && vector.v[2] > value && vector.v[3] > value; }
GLK_INLINE bool GLKVector4AllGreaterThanOrEqualToVector(GLKVector4 vectorLeft, GLKVector4 vectorRight) { return vectorLeft.v[0] >= vectorRight.v[0] && vectorLeft.v[1] >= vectorRight.v[1] && vectorLeft.v[2] >= vectorRight.v[2] && vectorLeft.v[3] >= vectorRight.v[3]; }
GLK_INLINE bool GLKVector4AllGreaterThanOrEqualToScalar(GLKVector4 vector, float value) { return vector.v[0] >= value && vector.v[1] >= value && vector.v[2] >= value && vector.v[3] >= value; }
GLK_INLINE float GLKVector4DotProduct(GLKVector4 vectorLeft, GLKVector4 vectorRight) { return vectorLeft.v[0] * vectorRight.v[0] + vectorLeft.v[1] * vectorRight.v[1] + vectorLeft.v[2] * vectorRight.v[2] + vectorLeft.v[3] * vectorRight.v[3]; }
GLK_INLINE float GLKVector4Length(GLKVector4 vector) { return sqrtf(vector.v[0] * vector.v[0] + vector.v[1] * vector.v[1] + vector.v[2] * vector.v[2] + vector.v[3] * vector.v[3]); }
GLK_INLINE float GLKVector4Distance(GLKVector4 vectorStart, GLKVector4 vectorEnd) { return GLKVector4Length(GLKVector4Subtract(vectorEnd, vectorStart)); }
GLK_INLINE GLKVector4 GLKVector4Normalize(GLKVector4 vector) { float scale = 1.0f / GLKVector4Length(vector); return GLKVector4MultiplyScalar(vector, scale); }
GLK_INLINE GLKVector4 GLKVector4Lerp(GLKVector4 vectorStart, GLKVector4 vectorEnd, float t) { GLKVector4 r = { { vectorStart.v[0] + (vectorEnd.v[0] - vectorStart.v[0]) * t, vectorStart.v[1] + (vectorEnd.v[1] - vectorStart.v[1]) * t, vectorStart.v[2] + (vectorEnd.v[2] - vectorStart.v[2]) * t, vectorStart.v[3] + (vectorEnd.v[3] - vectorStart.v[3]) * t } }; return r; }
GLK_INLINE GLKVector4 GLKVector4Project(GLKVector4 vectorToProject, GLKVector4 projectionVector) { float scale = GLKVector4DotProduct(projectionVector, vectorToProject) / GLKVector4DotProduct(projectionVector, projectionVector); return GLKVector4MultiplyScalar(projectionVector, scale); }
GLK_INLINE GLKVector4 GLKVector4MakeWithVector3(GLKVector3 vector3, float w) { GLKVector4 r = { { vector3.v[0], vector3.v[1], vector3.v[2], w } }; return r; }
GLK_INLINE GLKVector4 GLKVector4CrossProduct(GLKVector4 vectorLeft, GLKVector4 vectorRight) { GLKVector4 r = { { vectorLeft.v[1] * vectorRight.v[2] - vectorLeft.v[2] * vectorRight.v[1], vectorLeft.v[2] * vectorRight.v[0] - vectorLeft.v[0] * vectorRight.v[2], vectorLeft.v[0] * vectorRight.v[1] - vectorLeft.v[1] * vectorRight.v[0], 0.0f } }; return r; }
#ifdef __cplusplus
}
#endif
#endif
