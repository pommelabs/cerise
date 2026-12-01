/* cerise: <poll.h> (POSIX). */
#ifndef _CERISE_POLL_H_
#define _CERISE_POLL_H_
#include <sys/cdefs.h>
#define POLLIN 1
#define POLLPRI 2
#define POLLOUT 4
#define POLLRDNORM 64
#define POLLWRNORM 4
#define POLLRDBAND 128
#define POLLWRBAND 0x100
#define POLLEXTEND 0x200
#define POLLATTRIB 0x400
#define POLLNLINK 0x800
#define POLLWRITE 0x1000
#define POLLERR 8
#define POLLHUP 16
#define POLLNVAL 32
#define POLLSTANDARD 511
typedef unsigned int nfds_t;
struct pollfd {
	int fd;
	short events;
	short revents;
};
__BEGIN_DECLS
int poll(struct pollfd *, nfds_t, int);
__END_DECLS
#endif
