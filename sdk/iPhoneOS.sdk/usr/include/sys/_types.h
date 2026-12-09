/* cerise: underlying integer types shared by the C headers. Each public
   typedef names the same C type iOS uses, because C++ mangles the C type. */
#ifndef _CERISE_SYS__TYPES_H_
#define _CERISE_SYS__TYPES_H_

#ifdef __cplusplus
#define __DARWIN_NULL __null
#else
#define __DARWIN_NULL ((void *)0)
#endif
#include <sys/cdefs.h>

typedef signed char __int8_t;
typedef unsigned char __uint8_t;
typedef short __int16_t;
typedef unsigned short __uint16_t;
typedef int __int32_t;
typedef unsigned int __uint32_t;
typedef long long __int64_t;
typedef unsigned long long __uint64_t;
typedef long __intptr_t;
typedef unsigned long __uintptr_t;
typedef __INTMAX_TYPE__ __intmax_t;
typedef __UINTMAX_TYPE__ __uintmax_t;

typedef unsigned long __size_t;
typedef long __ssize_t;
typedef __PTRDIFF_TYPE__ __ptrdiff_t;
#ifdef __cplusplus
typedef wchar_t __wchar_t;
#else
typedef int __wchar_t;
#endif
typedef int __wint_t;
typedef long long __blkcnt_t;
typedef int __blksize_t;
typedef unsigned long __clock_t;
typedef int __dev_t;
typedef unsigned int __fsblkcnt_t;
typedef unsigned int __fsfilcnt_t;
typedef unsigned int __gid_t;
typedef unsigned int __id_t;
typedef unsigned long long __ino_t;
typedef unsigned short __mode_t;
typedef unsigned short __nlink_t;
typedef long long __off_t;
typedef int __pid_t;
typedef int __suseconds_t;
typedef long __time_t;
typedef unsigned int __uid_t;
typedef unsigned int __useconds_t;
typedef unsigned int __socklen_t;
typedef unsigned char __sa_family_t;
typedef unsigned short __in_port_t;
typedef unsigned int __in_addr_t;
typedef unsigned int __sigset_t;
typedef unsigned int __clockid_t;
typedef int __key_t;
typedef unsigned int __mach_port_t;
typedef __uint32_t __ct_rune_t;
typedef __int32_t __rune_t;
typedef __builtin_va_list __va_list;

typedef union {
	char __mbstate8[128];
	long long _mbstateL;
} __mbstate_t;

/* pthread types: opaque, sized and aligned like iOS's. */
#define __CERISE_OPAQUE(name, total) \
	struct name { long __sig; char __opaque[(total) - sizeof(long)]; }
#if __LP64__
__CERISE_OPAQUE(__cerise_pthread_attr, 64);
__CERISE_OPAQUE(__cerise_pthread_mutex, 64);
__CERISE_OPAQUE(__cerise_pthread_mutexattr, 16);
__CERISE_OPAQUE(__cerise_pthread_cond, 48);
__CERISE_OPAQUE(__cerise_pthread_condattr, 16);
__CERISE_OPAQUE(__cerise_pthread_rwlock, 200);
__CERISE_OPAQUE(__cerise_pthread_rwlockattr, 24);
__CERISE_OPAQUE(__cerise_pthread_once, 16);
#else
__CERISE_OPAQUE(__cerise_pthread_attr, 40);
__CERISE_OPAQUE(__cerise_pthread_mutex, 44);
__CERISE_OPAQUE(__cerise_pthread_mutexattr, 12);
__CERISE_OPAQUE(__cerise_pthread_cond, 28);
__CERISE_OPAQUE(__cerise_pthread_condattr, 8);
__CERISE_OPAQUE(__cerise_pthread_rwlock, 128);
__CERISE_OPAQUE(__cerise_pthread_rwlockattr, 16);
__CERISE_OPAQUE(__cerise_pthread_once, 8);
#endif
/* A thread: complete, as on iOS, because pthread_cleanup_push and
   pthread_cleanup_pop (macros) keep a thread's cleanup handlers, newest
   first, in it, where pthread_exit and cancellation find and run them. */
struct __cerise_pthread_handler {
	void (*__routine)(void *);
	void *__arg;
	struct __cerise_pthread_handler *__next;
};
struct __cerise_pthread {
	long __sig;
	struct __cerise_pthread_handler *__cleanup_stack;
#if __LP64__
	char __opaque[8176];
#else
	char __opaque[4088];
#endif
};
typedef struct __cerise_pthread *__pthread_t;
typedef unsigned long __pthread_key_t;

#endif
