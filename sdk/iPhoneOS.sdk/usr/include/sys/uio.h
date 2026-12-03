/* cerise: <sys/uio.h> (POSIX). */
#ifndef _CERISE_SYS_UIO_H_
#define _CERISE_SYS_UIO_H_
#include <sys/cdefs.h>
#define __need_size_t
#include <stddef.h>
#include <sys/_types.h>
struct iovec {
	void *iov_base;
	size_t iov_len;
};
enum uio_rw { UIO_READ, UIO_WRITE };
__BEGIN_DECLS
__ssize_t readv(int, const struct iovec *, int);
__ssize_t writev(int, const struct iovec *, int);
__ssize_t preadv(int, const struct iovec *, int, __off_t);
__ssize_t pwritev(int, const struct iovec *, int, __off_t);
__END_DECLS
#endif
