/* cerise: compiler and declaration helpers shared by the C headers. */
#ifndef _CERISE_SYS_CDEFS_H_
#define _CERISE_SYS_CDEFS_H_

/* Bounds-safety annotations (__counted_by, __unsafe_indexable, ...), which
   Apple's headers and code written for them use. */
#include <ptrcheck.h>

#if defined(__cplusplus)
#define __BEGIN_DECLS extern "C" {
#define __END_DECLS }
#else
#define __BEGIN_DECLS
#define __END_DECLS
#endif

#if defined(__cplusplus)
#define __restrict_arr
#else
#define __restrict_arr restrict
#endif
#ifndef __restrict
#define __restrict __restrict
#endif

#define __CONCAT(x, y) x ## y
#define __STRING(x) #x
#define __dead2 __attribute__((__noreturn__))
#define __pure2 __attribute__((__const__))
#define __unused __attribute__((__unused__))
#define __used __attribute__((__used__))
#define __cold __attribute__((__cold__))
#define __deprecated __attribute__((__deprecated__))
#define __deprecated_msg(m) __attribute__((__deprecated__(m)))
#define __unavailable __attribute__((__unavailable__))
#define __printflike(f, a) __attribute__((__format__(__printf__, f, a)))
#define __scanflike(f, a) __attribute__((__format__(__scanf__, f, a)))
#define __strftimelike(f) __attribute__((__format__(__strftime__, f, 0)))
#define __result_use_check __attribute__((__warn_unused_result__))
#define __alloc_size(...) __attribute__((__alloc_size__(__VA_ARGS__)))
#define __header_always_inline static __inline__ __attribute__((__always_inline__))
#define __exported __attribute__((__visibility__("default")))
#define __exported_push _Pragma("GCC visibility push(default)")
#define __exported_pop _Pragma("GCC visibility pop")
#define __DARWIN_ALIAS(sym)
#define __DARWIN_ALIAS_C(sym)
#define __DARWIN_NOCANCEL(sym)
#define __DARWIN_INODE64(sym)
#define __DARWIN_1050(sym)
#define __DARWIN_EXTSN(sym)
#define __swift_unavailable(m) __attribute__((__availability__(swift, unavailable, message = m)))
#define __API_AVAILABLE(...)
#define __API_DEPRECATED(...)
#define __API_DEPRECATED_WITH_REPLACEMENT(...)
#define __API_UNAVAILABLE(...)
#define __OSX_AVAILABLE(v)
#define __IOS_AVAILABLE(v)
#define __TVOS_AVAILABLE(v)
#define __WATCHOS_AVAILABLE(v)
#define __OSX_AVAILABLE_STARTING(m, i)
#define __OSX_AVAILABLE_BUT_DEPRECATED(...)
#define __OSX_AVAILABLE_BUT_DEPRECATED_MSG(...)
#define __IOS_PROHIBITED
#define __TVOS_PROHIBITED
#define __WATCHOS_PROHIBITED
#define __OSX_UNAVAILABLE
#define __IOS_UNAVAILABLE

#define __DARWIN_C_ANSI 010000L
#define __DARWIN_C_FULL 900000L
#define __DARWIN_C_LEVEL __DARWIN_C_FULL
#define __DARWIN_UNIX03 1
#define __DARWIN_64_BIT_INO_T 1
#define __DARWIN_SUF_EXTSN ""

#define __CAST_AWAY_QUALIFIER(v, q, t) ((t)(__uintptr_t)(v))
#define __offsetof(t, m) __builtin_offsetof(t, m)

#if __has_feature(nullability)
#define __CERISE_NULLABLE _Nullable
#define __CERISE_NONNULL _Nonnull
#else
#define __CERISE_NULLABLE
#define __CERISE_NONNULL
#endif

/* Pointer annotations for the kernel; empty for apps. */
#define __kernel_ptr_semantics
#define __kernel_data_semantics
#define __kernel_dual_semantics

#ifndef __has_attribute
#define __has_attribute(x) 0
#endif

#endif
