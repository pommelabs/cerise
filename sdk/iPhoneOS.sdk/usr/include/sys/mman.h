/* cerise: <sys/mman.h> (POSIX). */
#ifndef _CERISE_SYS_MMAN_H_
#define _CERISE_SYS_MMAN_H_
#include <sys/cdefs.h>
#define __need_size_t
#include <stddef.h>
#include <sys/types.h>

#define PROT_NONE 0
#define PROT_READ 1
#define PROT_WRITE 2
#define PROT_EXEC 4
#define MAP_SHARED 1
#define MAP_PRIVATE 2
#define MAP_FIXED 16
#define MAP_ANON 0x1000
#define MAP_ANONYMOUS 0x1000
#define MAP_JIT 0x800
#define MAP_NORESERVE 64
#define MAP_FILE 0
#define MAP_NOCACHE 0x400
#define MS_ASYNC 1
#define MS_SYNC 16
#define MS_INVALIDATE 2
#define MADV_NORMAL 0
#define MADV_RANDOM 1
#define MADV_SEQUENTIAL 2
#define MADV_WILLNEED 3
#define MADV_DONTNEED 4
#define MADV_FREE 5
#define MADV_ZERO_WIRED_PAGES 6
#define MADV_FREE_REUSABLE 7
#define MADV_FREE_REUSE 8
#define POSIX_MADV_NORMAL 0
#define POSIX_MADV_RANDOM 1
#define POSIX_MADV_SEQUENTIAL 2
#define POSIX_MADV_WILLNEED 3
#define POSIX_MADV_DONTNEED 4
#define MCL_CURRENT 1
#define MCL_FUTURE 2
#define MINCORE_INCORE 1
#define MAP_FAILED ((void *)-1)
#define MAP_COPY MAP_PRIVATE

__BEGIN_DECLS
int mlockall(int);
int munlockall(void);
int mlock(const void *, size_t);
void *mmap(void *, size_t, int, int, int, off_t);
int mprotect(void *, size_t, int);
int msync(void *, size_t, int);
int munlock(const void *, size_t);
int munmap(void *, size_t);
int shm_open(const char *, int, ...);
int shm_unlink(const char *);
int posix_madvise(void *, size_t, int);
int madvise(void *, size_t, int);
int mincore(const void *, size_t, char *);
int minherit(void *, size_t, int);
__END_DECLS
#endif
