/* cerise: GLKVector3 functions. Written from Apple's GLKit documentation. */
#ifndef __GLK_VECTOR_3_H
#define __GLK_VECTOR_3_H
#include <stdbool.h>
#include <math.h>
#include <GLKit/GLKitBase.h>
#include <GLKit/GLKMathTypes.h>
#ifdef __cplusplus
extern "C" {
#endif
GLK_INLINE GLKVector3 GLKVector3Make(float x, float y, float z) { GLKVector3 r = { { x, y, z } }; return r; }
GLK_INLINE GLKVector3 GLKVector3MakeWithArray(float values[3]) { GLKVector3 r = { { values[0], values[1], values[2] } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Negate(GLKVector3 vector) { GLKVector3 r = { { -vector.v[0], -vector.v[1], -vector.v[2] } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Add(GLKVector3 vectorLeft, GLKVector3 vectorRight) { GLKVector3 r = { { vectorLeft.v[0] + vectorRight.v[0], vectorLeft.v[1] + vectorRight.v[1], vectorLeft.v[2] + vectorRight.v[2] } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Subtract(GLKVector3 vectorLeft, GLKVector3 vectorRight) { GLKVector3 r = { { vectorLeft.v[0] - vectorRight.v[0], vectorLeft.v[1] - vectorRight.v[1], vectorLeft.v[2] - vectorRight.v[2] } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Multiply(GLKVector3 vectorLeft, GLKVector3 vectorRight) { GLKVector3 r = { { vectorLeft.v[0] * vectorRight.v[0], vectorLeft.v[1] * vectorRight.v[1], vectorLeft.v[2] * vectorRight.v[2] } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Divide(GLKVector3 vectorLeft, GLKVector3 vectorRight) { GLKVector3 r = { { vectorLeft.v[0] / vectorRight.v[0], vectorLeft.v[1] / vectorRight.v[1], vectorLeft.v[2] / vectorRight.v[2] } }; return r; }
GLK_INLINE GLKVector3 GLKVector3AddScalar(GLKVector3 vector, float value) { GLKVector3 r = { { vector.v[0] + value, vector.v[1] + value, vector.v[2] + value } }; return r; }
GLK_INLINE GLKVector3 GLKVector3SubtractScalar(GLKVector3 vector, float value) { GLKVector3 r = { { vector.v[0] - value, vector.v[1] - value, vector.v[2] - value } }; return r; }
GLK_INLINE GLKVector3 GLKVector3MultiplyScalar(GLKVector3 vector, float value) { GLKVector3 r = { { vector.v[0] * value, vector.v[1] * value, vector.v[2] * value } }; return r; }
GLK_INLINE GLKVector3 GLKVector3DivideScalar(GLKVector3 vector, float value) { GLKVector3 r = { { vector.v[0] / value, vector.v[1] / value, vector.v[2] / value } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Maximum(GLKVector3 vectorLeft, GLKVector3 vectorRight) { GLKVector3 r = { { (vectorLeft.v[0] > vectorRight.v[0] ? vectorLeft.v[0] : vectorRight.v[0]), (vectorLeft.v[1] > vectorRight.v[1] ? vectorLeft.v[1] : vectorRight.v[1]), (vectorLeft.v[2] > vectorRight.v[2] ? vectorLeft.v[2] : vectorRight.v[2]) } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Minimum(GLKVector3 vectorLeft, GLKVector3 vectorRight) { GLKVector3 r = { { (vectorLeft.v[0] < vectorRight.v[0] ? vectorLeft.v[0] : vectorRight.v[0]), (vectorLeft.v[1] < vectorRight.v[1] ? vectorLeft.v[1] : vectorRight.v[1]), (vectorLeft.v[2] < vectorRight.v[2] ? vectorLeft.v[2] : vectorRight.v[2]) } }; return r; }
GLK_INLINE bool GLKVector3AllEqualToVector(GLKVector3 vectorLeft, GLKVector3 vectorRight) { return vectorLeft.v[0] == vectorRight.v[0] && vectorLeft.v[1] == vectorRight.v[1] && vectorLeft.v[2] == vectorRight.v[2]; }
GLK_INLINE bool GLKVector3AllEqualToScalar(GLKVector3 vector, float value) { return vector.v[0] == value && vector.v[1] == value && vector.v[2] == value; }
GLK_INLINE bool GLKVector3AllGreaterThanVector(GLKVector3 vectorLeft, GLKVector3 vectorRight) { return vectorLeft.v[0] > vectorRight.v[0] && vectorLeft.v[1] > vectorRight.v[1] && vectorLeft.v[2] > vectorRight.v[2]; }
GLK_INLINE bool GLKVector3AllGreaterThanScalar(GLKVector3 vector, float value) { return vector.v[0] > value && vector.v[1] > value && vector.v[2] > value; }
GLK_INLINE bool GLKVector3AllGreaterThanOrEqualToVector(GLKVector3 vectorLeft, GLKVector3 vectorRight) { return vectorLeft.v[0] >= vectorRight.v[0] && vectorLeft.v[1] >= vectorRight.v[1] && vectorLeft.v[2] >= vectorRight.v[2]; }
GLK_INLINE bool GLKVector3AllGreaterThanOrEqualToScalar(GLKVector3 vector, float value) { return vector.v[0] >= value && vector.v[1] >= value && vector.v[2] >= value; }
GLK_INLINE float GLKVector3DotProduct(GLKVector3 vectorLeft, GLKVector3 vectorRight) { return vectorLeft.v[0] * vectorRight.v[0] + vectorLeft.v[1] * vectorRight.v[1] + vectorLeft.v[2] * vectorRight.v[2]; }
GLK_INLINE float GLKVector3Length(GLKVector3 vector) { return sqrtf(vector.v[0] * vector.v[0] + vector.v[1] * vector.v[1] + vector.v[2] * vector.v[2]); }
GLK_INLINE float GLKVector3Distance(GLKVector3 vectorStart, GLKVector3 vectorEnd) { return GLKVector3Length(GLKVector3Subtract(vectorEnd, vectorStart)); }
GLK_INLINE GLKVector3 GLKVector3Normalize(GLKVector3 vector) { float scale = 1.0f / GLKVector3Length(vector); return GLKVector3MultiplyScalar(vector, scale); }
GLK_INLINE GLKVector3 GLKVector3Lerp(GLKVector3 vectorStart, GLKVector3 vectorEnd, float t) { GLKVector3 r = { { vectorStart.v[0] + (vectorEnd.v[0] - vectorStart.v[0]) * t, vectorStart.v[1] + (vectorEnd.v[1] - vectorStart.v[1]) * t, vectorStart.v[2] + (vectorEnd.v[2] - vectorStart.v[2]) * t } }; return r; }
GLK_INLINE GLKVector3 GLKVector3Project(GLKVector3 vectorToProject, GLKVector3 projectionVector) { float scale = GLKVector3DotProduct(projectionVector, vectorToProject) / GLKVector3DotProduct(projectionVector, projectionVector); return GLKVector3MultiplyScalar(projectionVector, scale); }
GLK_INLINE GLKVector3 GLKVector3CrossProduct(GLKVector3 vectorLeft, GLKVector3 vectorRight) { GLKVector3 r = { { vectorLeft.v[1] * vectorRight.v[2] - vectorLeft.v[2] * vectorRight.v[1], vectorLeft.v[2] * vectorRight.v[0] - vectorLeft.v[0] * vectorRight.v[2], vectorLeft.v[0] * vectorRight.v[1] - vectorLeft.v[1] * vectorRight.v[0] } }; return r; }
#ifdef __cplusplus
}
#endif
#endif
