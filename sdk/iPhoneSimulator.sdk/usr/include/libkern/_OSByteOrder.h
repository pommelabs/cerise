/* cerise: byte swapping. */
#ifndef _CERISE_LIBKERN__OSBYTEORDER_H_
#define _CERISE_LIBKERN__OSBYTEORDER_H_
#include <sys/_types.h>
static __inline__ __uint16_t _OSSwapInt16(__uint16_t x) { return __builtin_bswap16(x); }
static __inline__ __uint32_t _OSSwapInt32(__uint32_t x) { return __builtin_bswap32(x); }
static __inline__ __uint64_t _OSSwapInt64(__uint64_t x) { return __builtin_bswap64(x); }
/* The builtins fold constants, so swaps can initialize statics, as with
   Apple's headers. */
#define __DARWIN_OSSwapInt16(x) ((__uint16_t)__builtin_bswap16((__uint16_t)(x)))
#define __DARWIN_OSSwapInt32(x) ((__uint32_t)__builtin_bswap32((__uint32_t)(x)))
#define __DARWIN_OSSwapInt64(x) ((__uint64_t)__builtin_bswap64((__uint64_t)(x)))
#endif
