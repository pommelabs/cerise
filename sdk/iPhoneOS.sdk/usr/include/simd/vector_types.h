/* cerise: simd vector types. Clang extended vectors, named as Apple's
 * simd documentation describes them (developer.apple.com/documentation/
 * accelerate/simd). simd_typeN and its vector_typeN alias. */
#ifndef __CERISE_SIMD_VECTOR_TYPES__
#define __CERISE_SIMD_VECTOR_TYPES__
#include <simd/base.h>

typedef __attribute__((__ext_vector_type__(2))) char simd_char2;
typedef simd_char2 vector_char2;
typedef __attribute__((__ext_vector_type__(3))) char simd_char3;
typedef simd_char3 vector_char3;
typedef __attribute__((__ext_vector_type__(4))) char simd_char4;
typedef simd_char4 vector_char4;
typedef __attribute__((__ext_vector_type__(8))) char simd_char8;
typedef simd_char8 vector_char8;
typedef __attribute__((__ext_vector_type__(16))) char simd_char16;
typedef simd_char16 vector_char16;
typedef char simd_char1;

typedef __attribute__((__ext_vector_type__(2))) unsigned char simd_uchar2;
typedef simd_uchar2 vector_uchar2;
typedef __attribute__((__ext_vector_type__(3))) unsigned char simd_uchar3;
typedef simd_uchar3 vector_uchar3;
typedef __attribute__((__ext_vector_type__(4))) unsigned char simd_uchar4;
typedef simd_uchar4 vector_uchar4;
typedef __attribute__((__ext_vector_type__(8))) unsigned char simd_uchar8;
typedef simd_uchar8 vector_uchar8;
typedef __attribute__((__ext_vector_type__(16))) unsigned char simd_uchar16;
typedef simd_uchar16 vector_uchar16;
typedef unsigned char simd_uchar1;

typedef __attribute__((__ext_vector_type__(2))) short simd_short2;
typedef simd_short2 vector_short2;
typedef __attribute__((__ext_vector_type__(3))) short simd_short3;
typedef simd_short3 vector_short3;
typedef __attribute__((__ext_vector_type__(4))) short simd_short4;
typedef simd_short4 vector_short4;
typedef __attribute__((__ext_vector_type__(8))) short simd_short8;
typedef simd_short8 vector_short8;
typedef __attribute__((__ext_vector_type__(16))) short simd_short16;
typedef simd_short16 vector_short16;
typedef short simd_short1;

typedef __attribute__((__ext_vector_type__(2))) unsigned short simd_ushort2;
typedef simd_ushort2 vector_ushort2;
typedef __attribute__((__ext_vector_type__(3))) unsigned short simd_ushort3;
typedef simd_ushort3 vector_ushort3;
typedef __attribute__((__ext_vector_type__(4))) unsigned short simd_ushort4;
typedef simd_ushort4 vector_ushort4;
typedef __attribute__((__ext_vector_type__(8))) unsigned short simd_ushort8;
typedef simd_ushort8 vector_ushort8;
typedef __attribute__((__ext_vector_type__(16))) unsigned short simd_ushort16;
typedef simd_ushort16 vector_ushort16;
typedef unsigned short simd_ushort1;

typedef __attribute__((__ext_vector_type__(2))) int simd_int2;
typedef simd_int2 vector_int2;
typedef __attribute__((__ext_vector_type__(3))) int simd_int3;
typedef simd_int3 vector_int3;
typedef __attribute__((__ext_vector_type__(4))) int simd_int4;
typedef simd_int4 vector_int4;
typedef __attribute__((__ext_vector_type__(8))) int simd_int8;
typedef simd_int8 vector_int8;
typedef __attribute__((__ext_vector_type__(16))) int simd_int16;
typedef simd_int16 vector_int16;
typedef int simd_int1;

typedef __attribute__((__ext_vector_type__(2))) unsigned int simd_uint2;
typedef simd_uint2 vector_uint2;
typedef __attribute__((__ext_vector_type__(3))) unsigned int simd_uint3;
typedef simd_uint3 vector_uint3;
typedef __attribute__((__ext_vector_type__(4))) unsigned int simd_uint4;
typedef simd_uint4 vector_uint4;
typedef __attribute__((__ext_vector_type__(8))) unsigned int simd_uint8;
typedef simd_uint8 vector_uint8;
typedef __attribute__((__ext_vector_type__(16))) unsigned int simd_uint16;
typedef simd_uint16 vector_uint16;
typedef unsigned int simd_uint1;

typedef __attribute__((__ext_vector_type__(2))) long simd_long2;
typedef simd_long2 vector_long2;
typedef __attribute__((__ext_vector_type__(3))) long simd_long3;
typedef simd_long3 vector_long3;
typedef __attribute__((__ext_vector_type__(4))) long simd_long4;
typedef simd_long4 vector_long4;
typedef __attribute__((__ext_vector_type__(8))) long simd_long8;
typedef simd_long8 vector_long8;
typedef long simd_long1;

typedef __attribute__((__ext_vector_type__(2))) unsigned long simd_ulong2;
typedef simd_ulong2 vector_ulong2;
typedef __attribute__((__ext_vector_type__(3))) unsigned long simd_ulong3;
typedef simd_ulong3 vector_ulong3;
typedef __attribute__((__ext_vector_type__(4))) unsigned long simd_ulong4;
typedef simd_ulong4 vector_ulong4;
typedef __attribute__((__ext_vector_type__(8))) unsigned long simd_ulong8;
typedef simd_ulong8 vector_ulong8;
typedef unsigned long simd_ulong1;

typedef __attribute__((__ext_vector_type__(2))) float simd_float2;
typedef simd_float2 vector_float2;
typedef __attribute__((__ext_vector_type__(3))) float simd_float3;
typedef simd_float3 vector_float3;
typedef __attribute__((__ext_vector_type__(4))) float simd_float4;
typedef simd_float4 vector_float4;
typedef __attribute__((__ext_vector_type__(8))) float simd_float8;
typedef simd_float8 vector_float8;
typedef __attribute__((__ext_vector_type__(16))) float simd_float16;
typedef simd_float16 vector_float16;
typedef float simd_float1;

typedef __attribute__((__ext_vector_type__(2))) double simd_double2;
typedef simd_double2 vector_double2;
typedef __attribute__((__ext_vector_type__(3))) double simd_double3;
typedef simd_double3 vector_double3;
typedef __attribute__((__ext_vector_type__(4))) double simd_double4;
typedef simd_double4 vector_double4;
typedef __attribute__((__ext_vector_type__(8))) double simd_double8;
typedef simd_double8 vector_double8;
typedef double simd_double1;

#endif
