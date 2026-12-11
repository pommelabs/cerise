/* cerise: simd_make_typeN, building a vector from scalars. */
#ifndef __CERISE_SIMD_VECTOR_MAKE__
#define __CERISE_SIMD_VECTOR_MAKE__
#include <simd/vector_types.h>

static inline __attribute__((__always_inline__)) simd_char2 simd_make_char2(simd_char1 x, simd_char1 y) { simd_char2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_char3 simd_make_char3(simd_char1 x, simd_char1 y, simd_char1 z) { simd_char3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_char4 simd_make_char4(simd_char1 x, simd_char1 y, simd_char1 z, simd_char1 w) { simd_char4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_uchar2 simd_make_uchar2(simd_uchar1 x, simd_uchar1 y) { simd_uchar2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_uchar3 simd_make_uchar3(simd_uchar1 x, simd_uchar1 y, simd_uchar1 z) { simd_uchar3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_uchar4 simd_make_uchar4(simd_uchar1 x, simd_uchar1 y, simd_uchar1 z, simd_uchar1 w) { simd_uchar4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_short2 simd_make_short2(simd_short1 x, simd_short1 y) { simd_short2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_short3 simd_make_short3(simd_short1 x, simd_short1 y, simd_short1 z) { simd_short3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_short4 simd_make_short4(simd_short1 x, simd_short1 y, simd_short1 z, simd_short1 w) { simd_short4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_ushort2 simd_make_ushort2(simd_ushort1 x, simd_ushort1 y) { simd_ushort2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_ushort3 simd_make_ushort3(simd_ushort1 x, simd_ushort1 y, simd_ushort1 z) { simd_ushort3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_ushort4 simd_make_ushort4(simd_ushort1 x, simd_ushort1 y, simd_ushort1 z, simd_ushort1 w) { simd_ushort4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_int2 simd_make_int2(simd_int1 x, simd_int1 y) { simd_int2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_int3 simd_make_int3(simd_int1 x, simd_int1 y, simd_int1 z) { simd_int3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_int4 simd_make_int4(simd_int1 x, simd_int1 y, simd_int1 z, simd_int1 w) { simd_int4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_uint2 simd_make_uint2(simd_uint1 x, simd_uint1 y) { simd_uint2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_uint3 simd_make_uint3(simd_uint1 x, simd_uint1 y, simd_uint1 z) { simd_uint3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_uint4 simd_make_uint4(simd_uint1 x, simd_uint1 y, simd_uint1 z, simd_uint1 w) { simd_uint4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_long2 simd_make_long2(simd_long1 x, simd_long1 y) { simd_long2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_long3 simd_make_long3(simd_long1 x, simd_long1 y, simd_long1 z) { simd_long3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_long4 simd_make_long4(simd_long1 x, simd_long1 y, simd_long1 z, simd_long1 w) { simd_long4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_ulong2 simd_make_ulong2(simd_ulong1 x, simd_ulong1 y) { simd_ulong2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_ulong3 simd_make_ulong3(simd_ulong1 x, simd_ulong1 y, simd_ulong1 z) { simd_ulong3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_ulong4 simd_make_ulong4(simd_ulong1 x, simd_ulong1 y, simd_ulong1 z, simd_ulong1 w) { simd_ulong4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_float2 simd_make_float2(simd_float1 x, simd_float1 y) { simd_float2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_float3 simd_make_float3(simd_float1 x, simd_float1 y, simd_float1 z) { simd_float3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_float4 simd_make_float4(simd_float1 x, simd_float1 y, simd_float1 z, simd_float1 w) { simd_float4 r = {x, y, z, w}; return r; }
static inline __attribute__((__always_inline__)) simd_double2 simd_make_double2(simd_double1 x, simd_double1 y) { simd_double2 r = {x, y}; return r; }
static inline __attribute__((__always_inline__)) simd_double3 simd_make_double3(simd_double1 x, simd_double1 y, simd_double1 z) { simd_double3 r = {x, y, z}; return r; }
static inline __attribute__((__always_inline__)) simd_double4 simd_make_double4(simd_double1 x, simd_double1 y, simd_double1 z, simd_double1 w) { simd_double4 r = {x, y, z, w}; return r; }

static inline __attribute__((__always_inline__)) simd_float4x4 simd_matrix(simd_float4 c0, simd_float4 c1, simd_float4 c2, simd_float4 c3) { simd_float4x4 m = {{c0, c1, c2, c3}}; return m; }

#endif
