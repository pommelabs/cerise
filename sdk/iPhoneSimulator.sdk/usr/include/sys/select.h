/* cerise: <sys/select.h> (POSIX). */
#ifndef _CERISE_SYS_SELECT_H_
#define _CERISE_SYS_SELECT_H_
#include <sys/cdefs.h>
#include <sys/types.h>
#include <sys/_timespec.h>
#include <signal.h>

__BEGIN_DECLS
int pselect(int, fd_set *__restrict, fd_set *__restrict, fd_set *__restrict,
            const struct timespec *__restrict, const sigset_t *__restrict);
int select(int, fd_set *__restrict, fd_set *__restrict, fd_set *__restrict, struct timeval *__restrict);
__END_DECLS
#endif
