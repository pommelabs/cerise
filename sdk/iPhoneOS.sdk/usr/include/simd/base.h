/* cerise: simd's shared macros. */
#ifndef __CERISE_SIMD_BASE__
#define __CERISE_SIMD_BASE__
#define SIMD_COMPILER_HAS_REQUIRED_FEATURES 1
#define SIMD_CFUNC static inline __attribute__((__always_inline__, __overloadable__))
#define SIMD_NOINLINE __attribute__((__overloadable__))
#endif
