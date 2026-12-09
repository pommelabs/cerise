/* cerise: Foundation's byte-order functions. iOS devices are
   little-endian, so the Little and Host forms are the same and the Big
   forms swap. Written from Apple's Foundation documentation
   (developer.apple.com/documentation/foundation/byte_order_utilities). */
#import <Foundation/NSObjCRuntime.h>

enum {
    NS_UnknownByteOrder = 0,
    NS_LittleEndian = 1,
    NS_BigEndian = 2,
};

NS_INLINE long NSHostByteOrder(void) {
    return NS_LittleEndian;
}

NS_INLINE unsigned short NSSwapShort(unsigned short inv) {
    return __builtin_bswap16(inv);
}
NS_INLINE unsigned short NSSwapBigShortToHost(unsigned short x) {
    return NSSwapShort(x);
}
NS_INLINE unsigned short NSSwapHostShortToBig(unsigned short x) {
    return NSSwapShort(x);
}
NS_INLINE unsigned short NSSwapLittleShortToHost(unsigned short x) {
    return x;
}
NS_INLINE unsigned short NSSwapHostShortToLittle(unsigned short x) {
    return x;
}

NS_INLINE unsigned int NSSwapInt(unsigned int inv) {
    return __builtin_bswap32(inv);
}
NS_INLINE unsigned int NSSwapBigIntToHost(unsigned int x) {
    return NSSwapInt(x);
}
NS_INLINE unsigned int NSSwapHostIntToBig(unsigned int x) {
    return NSSwapInt(x);
}
NS_INLINE unsigned int NSSwapLittleIntToHost(unsigned int x) {
    return x;
}
NS_INLINE unsigned int NSSwapHostIntToLittle(unsigned int x) {
    return x;
}

NS_INLINE unsigned long NSSwapLong(unsigned long inv) {
    return (unsigned long)(sizeof(unsigned long) == 8 ? __builtin_bswap64(inv) : __builtin_bswap32((unsigned int)inv));
}
NS_INLINE unsigned long NSSwapBigLongToHost(unsigned long x) {
    return NSSwapLong(x);
}
NS_INLINE unsigned long NSSwapHostLongToBig(unsigned long x) {
    return NSSwapLong(x);
}
NS_INLINE unsigned long NSSwapLittleLongToHost(unsigned long x) {
    return x;
}
NS_INLINE unsigned long NSSwapHostLongToLittle(unsigned long x) {
    return x;
}

NS_INLINE unsigned long long NSSwapLongLong(unsigned long long inv) {
    return __builtin_bswap64(inv);
}
NS_INLINE unsigned long long NSSwapBigLongLongToHost(unsigned long long x) {
    return NSSwapLongLong(x);
}
NS_INLINE unsigned long long NSSwapHostLongLongToBig(unsigned long long x) {
    return NSSwapLongLong(x);
}
NS_INLINE unsigned long long NSSwapLittleLongLongToHost(unsigned long long x) {
    return x;
}
NS_INLINE unsigned long long NSSwapHostLongLongToLittle(unsigned long long x) {
    return x;
}
