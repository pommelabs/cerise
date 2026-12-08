#ifndef _CERISE_OBJC_NSOBJCRUNTIME_H_
#define _CERISE_OBJC_NSOBJCRUNTIME_H_
/* 64-bit iOS uses long; 32-bit (armv7) uses int, which changes type
   encodings and C++ mangling, not only the size. */
#if __LP64__
typedef long NSInteger;
typedef unsigned long NSUInteger;
#define NSIntegerMax __LONG_MAX__
#define NSUIntegerMax (__LONG_MAX__ * 2UL + 1)
#else
typedef int NSInteger;
typedef unsigned int NSUInteger;
#define NSIntegerMax __INT_MAX__
#define NSUIntegerMax (__INT_MAX__ * 2U + 1)
#endif
#endif
