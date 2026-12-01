/* cerise: byte order helpers. */
#ifndef _CERISE_LIBKERN_OSBYTEORDER_H_
#define _CERISE_LIBKERN_OSBYTEORDER_H_
#include <libkern/_OSByteOrder.h>
#define OSSwapInt16(x) __DARWIN_OSSwapInt16(x)
#define OSSwapInt32(x) __DARWIN_OSSwapInt32(x)
#define OSSwapInt64(x) __DARWIN_OSSwapInt64(x)
#define OSSwapHostToBigInt16(x) OSSwapInt16(x)
#define OSSwapHostToBigInt32(x) OSSwapInt32(x)
#define OSSwapHostToBigInt64(x) OSSwapInt64(x)
#define OSSwapBigToHostInt16(x) OSSwapInt16(x)
#define OSSwapBigToHostInt32(x) OSSwapInt32(x)
#define OSSwapBigToHostInt64(x) OSSwapInt64(x)
#define OSSwapHostToLittleInt16(x) ((__uint16_t)(x))
#define OSSwapHostToLittleInt32(x) ((__uint32_t)(x))
#define OSSwapHostToLittleInt64(x) ((__uint64_t)(x))
#define OSSwapLittleToHostInt16(x) ((__uint16_t)(x))
#define OSSwapLittleToHostInt32(x) ((__uint32_t)(x))
#define OSSwapLittleToHostInt64(x) ((__uint64_t)(x))
#define OSLittleEndian 1
#define OSBigEndian 2
#define OSHostByteOrder() OSLittleEndian
#endif
