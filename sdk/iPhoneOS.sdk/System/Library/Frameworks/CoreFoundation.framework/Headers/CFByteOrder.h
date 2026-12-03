/* cerise: CFByteOrder, the host's byte order and inline functions that
   swap integers between host, big-endian and little-endian order. */
#ifndef __COREFOUNDATION_CFBYTEORDER__
#define __COREFOUNDATION_CFBYTEORDER__
#include <CoreFoundation/CFBase.h>
#include <libkern/OSByteOrder.h>
CF_EXTERN_C_BEGIN
enum __CFByteOrder {
    CFByteOrderUnknown,
    CFByteOrderLittleEndian,
    CFByteOrderBigEndian
};
typedef CFIndex CFByteOrder;
CF_INLINE CFByteOrder CFByteOrderGetCurrent(void) { return CFByteOrderLittleEndian; }
CF_INLINE uint16_t CFSwapInt16(uint16_t arg) { return OSSwapInt16(arg); }
CF_INLINE uint32_t CFSwapInt32(uint32_t arg) { return OSSwapInt32(arg); }
CF_INLINE uint64_t CFSwapInt64(uint64_t arg) { return OSSwapInt64(arg); }
CF_INLINE uint16_t CFSwapInt16BigToHost(uint16_t arg) { return OSSwapBigToHostInt16(arg); }
CF_INLINE uint32_t CFSwapInt32BigToHost(uint32_t arg) { return OSSwapBigToHostInt32(arg); }
CF_INLINE uint64_t CFSwapInt64BigToHost(uint64_t arg) { return OSSwapBigToHostInt64(arg); }
CF_INLINE uint16_t CFSwapInt16HostToBig(uint16_t arg) { return OSSwapHostToBigInt16(arg); }
CF_INLINE uint32_t CFSwapInt32HostToBig(uint32_t arg) { return OSSwapHostToBigInt32(arg); }
CF_INLINE uint64_t CFSwapInt64HostToBig(uint64_t arg) { return OSSwapHostToBigInt64(arg); }
CF_INLINE uint16_t CFSwapInt16LittleToHost(uint16_t arg) { return OSSwapLittleToHostInt16(arg); }
CF_INLINE uint32_t CFSwapInt32LittleToHost(uint32_t arg) { return OSSwapLittleToHostInt32(arg); }
CF_INLINE uint64_t CFSwapInt64LittleToHost(uint64_t arg) { return OSSwapLittleToHostInt64(arg); }
CF_INLINE uint16_t CFSwapInt16HostToLittle(uint16_t arg) { return OSSwapHostToLittleInt16(arg); }
CF_INLINE uint32_t CFSwapInt32HostToLittle(uint32_t arg) { return OSSwapHostToLittleInt32(arg); }
CF_INLINE uint64_t CFSwapInt64HostToLittle(uint64_t arg) { return OSSwapHostToLittleInt64(arg); }
CF_EXTERN_C_END
#endif
