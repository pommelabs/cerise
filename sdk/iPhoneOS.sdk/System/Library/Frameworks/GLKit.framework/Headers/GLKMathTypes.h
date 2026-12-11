/* cerise: GLKit's vector, matrix and quaternion types. Written from
   Apple's GLKit documentation: matrices are column-major, m<column><row>. */
#ifndef __GLK_MATH_TYPES_H
#define __GLK_MATH_TYPES_H
#include <stdbool.h>
#include <math.h>

#if defined(__STRICT_ANSI__)
struct _GLKMatrix2 { float m[4]; } __attribute__((aligned(8)));
typedef struct _GLKMatrix2 GLKMatrix2;
struct _GLKMatrix3 { float m[9]; };
typedef struct _GLKMatrix3 GLKMatrix3;
struct _GLKMatrix4 { float m[16]; } __attribute__((aligned(16)));
typedef struct _GLKMatrix4 GLKMatrix4;
struct _GLKVector2 { float v[2]; } __attribute__((aligned(8)));
typedef struct _GLKVector2 GLKVector2;
struct _GLKVector3 { float v[3]; };
typedef struct _GLKVector3 GLKVector3;
struct _GLKVector4 { float v[4]; } __attribute__((aligned(16)));
typedef struct _GLKVector4 GLKVector4;
struct _GLKQuaternion { float q[4]; } __attribute__((aligned(16)));
typedef struct _GLKQuaternion GLKQuaternion;
#else
union _GLKMatrix2 {
    struct { float m00, m01; float m10, m11; };
    float m2[2][2];
    float m[4];
} __attribute__((aligned(8)));
typedef union _GLKMatrix2 GLKMatrix2;

union _GLKMatrix3 {
    struct { float m00, m01, m02; float m10, m11, m12; float m20, m21, m22; };
    float m[9];
};
typedef union _GLKMatrix3 GLKMatrix3;

union _GLKMatrix4 {
    struct {
        float m00, m01, m02, m03;
        float m10, m11, m12, m13;
        float m20, m21, m22, m23;
        float m30, m31, m32, m33;
    };
    float m[16];
} __attribute__((aligned(16)));
typedef union _GLKMatrix4 GLKMatrix4;

union _GLKVector2 {
    struct { float x, y; };
    struct { float s, t; };
    float v[2];
} __attribute__((aligned(8)));
typedef union _GLKVector2 GLKVector2;

union _GLKVector3 {
    struct { float x, y, z; };
    struct { float r, g, b; };
    struct { float s, t, p; };
    float v[3];
};
typedef union _GLKVector3 GLKVector3;

union _GLKVector4 {
    struct { float x, y, z, w; };
    struct { float r, g, b, a; };
    struct { float s, t, p, q; };
    float v[4];
} __attribute__((aligned(16)));
typedef union _GLKVector4 GLKVector4;

union _GLKQuaternion {
    struct { GLKVector3 v; float s; };
    struct { float x, y, z, w; };
    float q[4];
} __attribute__((aligned(16)));
typedef union _GLKQuaternion GLKQuaternion;
#endif
#endif
