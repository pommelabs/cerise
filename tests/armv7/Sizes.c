// C ABI checks: each header's types have iOS's sizes for the target.
#include <fenv.h>
#include <limits.h>
#include <pthread.h>
#include <setjmp.h>
#include <stddef.h>
#include <stdint.h>
#include <CoreFoundation/CoreFoundation.h>
#include <objc/objc.h>
#include <objc/NSObjCRuntime.h>
#include <TargetConditionals.h>

#define CHECK(c) _Static_assert(c, #c)
#if __LP64__
CHECK(sizeof(CGFloat) == 8 && sizeof(NSInteger) == 8 && sizeof(long) == 8);
CHECK(sizeof(pthread_mutex_t) == 64 && sizeof(pthread_cond_t) == 48);
CHECK(TARGET_RT_64_BIT && OBJC_BOOL_IS_BOOL);
#else
CHECK(sizeof(CGFloat) == 4 && sizeof(CGRect) == 16);
CHECK(sizeof(NSInteger) == 4 && _Generic((NSInteger)0, int: 1, default: 0));
CHECK(_Generic((BOOL)0, signed char: 1, default: 0) && !OBJC_BOOL_IS_BOOL);
CHECK(sizeof(pthread_t) == 4 && sizeof(pthread_attr_t) == 40);
CHECK(sizeof(pthread_mutex_t) == 44 && sizeof(pthread_mutexattr_t) == 12);
CHECK(sizeof(pthread_cond_t) == 28 && sizeof(pthread_condattr_t) == 8);
CHECK(sizeof(pthread_rwlock_t) == 128 && sizeof(pthread_rwlockattr_t) == 16);
CHECK(sizeof(pthread_once_t) == 8);
CHECK(sizeof(jmp_buf) == 112 && sizeof(fenv_t) == 16);
CHECK(LONG_MAX == INT32_MAX && SIZE_MAX == UINT32_MAX && INTPTR_MAX == INT32_MAX);
CHECK(sizeof(intmax_t) == 8 && sizeof(CFIndex) == 4);
CHECK(!TARGET_RT_64_BIT && TARGET_CPU_ARM && !TARGET_CPU_ARM64);
#endif
CHECK(_Generic((ptrdiff_t)0, __PTRDIFF_TYPE__: 1, default: 0));
CHECK(_Generic((size_t)0, __SIZE_TYPE__: 1, default: 0));
int cerise_sizes_checked;
