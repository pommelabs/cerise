/* cerise: <sys/types.h> (POSIX). */
#ifndef _CERISE_SYS_TYPES_H_
#define _CERISE_SYS_TYPES_H_
#include <sys/_types.h>
#define __need_size_t
#include <stddef.h>
#include <stddef.h>
#include <stdint.h>
#include <machine/endian.h>

typedef unsigned char u_char;
typedef unsigned short u_short;
typedef unsigned int u_int;
typedef unsigned long u_long;
typedef unsigned short ushort;
typedef unsigned int uint;
typedef __uint8_t u_int8_t;
typedef __uint16_t u_int16_t;
typedef __uint32_t u_int32_t;
typedef __uint64_t u_int64_t;
typedef __int64_t quad_t;
typedef __uint64_t u_quad_t;
typedef quad_t *qaddr_t;
typedef char *caddr_t;
typedef __int32_t daddr_t;
typedef __int32_t segsz_t;
typedef __int32_t swblk_t;
typedef __uint32_t fixpt_t;
typedef __int64_t register_t;
typedef __int64_t user_ssize_t;
typedef __uint64_t user_addr_t;
typedef __uint64_t user_size_t;
typedef __int64_t user_long_t;
typedef __uint64_t user_ulong_t;
typedef __int64_t user_time_t;
typedef __int64_t user_off_t;
typedef __uint64_t syscall_arg_t;

typedef __blkcnt_t blkcnt_t;
typedef __blksize_t blksize_t;
typedef __clock_t clock_t;
typedef __dev_t dev_t;
typedef __fsblkcnt_t fsblkcnt_t;
typedef __fsfilcnt_t fsfilcnt_t;
typedef __gid_t gid_t;
typedef __id_t id_t;
typedef __ino_t ino_t;
typedef __ino_t ino64_t;
typedef __key_t key_t;
typedef __mode_t mode_t;
typedef __nlink_t nlink_t;
typedef __off_t off_t;
typedef __pid_t pid_t;
typedef __ssize_t ssize_t;
typedef __suseconds_t suseconds_t;
typedef __time_t time_t;
typedef __uid_t uid_t;
typedef __useconds_t useconds_t;
typedef __int32_t errno_t_unused_;
typedef __size_t rsize_t;
#ifndef __CERISE_ERRNO_T
#define __CERISE_ERRNO_T
typedef int errno_t;
#endif

typedef __pthread_t pthread_t;
typedef struct __cerise_pthread_attr pthread_attr_t;
typedef struct __cerise_pthread_mutex pthread_mutex_t;
typedef struct __cerise_pthread_mutexattr pthread_mutexattr_t;
typedef struct __cerise_pthread_cond pthread_cond_t;
typedef struct __cerise_pthread_condattr pthread_condattr_t;
typedef struct __cerise_pthread_rwlock pthread_rwlock_t;
typedef struct __cerise_pthread_rwlockattr pthread_rwlockattr_t;
typedef struct __cerise_pthread_once pthread_once_t;
typedef __pthread_key_t pthread_key_t;

/* fd_set: a bit per descriptor up to FD_SETSIZE. */
#define FD_SETSIZE 0x400
#define __NFDBITS (sizeof(__int32_t) * 8)
#define NFDBITS __NFDBITS
#define __howmany(x, y) ((((x) % (y)) == 0) ? ((x) / (y)) : (((x) / (y)) + 1))
#define howmany(x, y) __howmany(x, y)
typedef __int32_t fd_mask;
typedef struct fd_set {
	__int32_t fds_bits[__howmany(FD_SETSIZE, __NFDBITS)];
} fd_set;
#define FD_SET(n, p) ((void)((p)->fds_bits[(unsigned long)(n) / __NFDBITS] |= (__int32_t)(1U << ((unsigned long)(n) % __NFDBITS))))
#define FD_CLR(n, p) ((void)((p)->fds_bits[(unsigned long)(n) / __NFDBITS] &= ~(__int32_t)(1U << ((unsigned long)(n) % __NFDBITS))))
#define FD_ISSET(n, p) (((p)->fds_bits[(unsigned long)(n) / __NFDBITS] & (__int32_t)(1U << ((unsigned long)(n) % __NFDBITS))) != 0)
#define FD_ZERO(p) __builtin_memset((p), 0, sizeof(*(p)))
#define FD_COPY(f, t) __builtin_memcpy((t), (f), sizeof(*(f)))

#define major(x) ((__int32_t)(((__uint32_t)(x) >> 24) & 0xff))
#define minor(x) ((__int32_t)((x) & 0xffffff))
#define makedev(x, y) ((dev_t)(((x) << 24) | (y)))
#endif
