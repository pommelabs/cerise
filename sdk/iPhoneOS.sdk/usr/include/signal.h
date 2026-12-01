/* cerise: <signal.h> (C17 7.14, POSIX). */
#ifndef _CERISE_SIGNAL_H_
#define _CERISE_SIGNAL_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#include <sys/signal.h>
#include <sys/_timespec.h>

typedef int sig_atomic_t;
#ifndef _CERISE_PTHREAD_T
#define _CERISE_PTHREAD_T
typedef __pthread_t pthread_t;
#endif

extern const char *const sys_signame[NSIG];
extern const char *const sys_siglist[NSIG];

__BEGIN_DECLS
int raise(int);
void (*bsd_signal(int, void (*)(int)))(int);
int kill(pid_t, int);
int killpg(pid_t, int);
int pthread_kill(pthread_t, int);
int pthread_sigmask(int, const sigset_t *, sigset_t *);
int sigaction(int, const struct sigaction *__restrict, struct sigaction *__restrict);
int sigaddset(sigset_t *, int);
int sigaltstack(const stack_t *__restrict, stack_t *__restrict);
int sigdelset(sigset_t *, int);
int sigemptyset(sigset_t *);
int sigfillset(sigset_t *);
int sighold(int);
int sigignore(int);
int siginterrupt(int, int);
int sigismember(const sigset_t *, int);
int sigpause(int);
int sigpending(sigset_t *);
int sigprocmask(int, const sigset_t *__restrict, sigset_t *__restrict);
int sigrelse(int);
void (*sigset(int, void (*)(int)))(int);
int sigsuspend(const sigset_t *);
int sigwait(const sigset_t *__restrict, int *__restrict);
void psignal(unsigned int, const char *);
int sigblock(int);
int sigsetmask(int);
int sigvec(int, struct sigvec *, struct sigvec *);
__END_DECLS

/* The set operations are macros, as on iOS; the functions also exist. */
#define __cerise_sigbit(n) (1U << ((n) - 1))
#define sigaddset(set, signo) (*(set) |= __cerise_sigbit(signo), 0)
#define sigdelset(set, signo) (*(set) &= ~__cerise_sigbit(signo), 0)
#define sigemptyset(set) (*(set) = 0, 0)
#define sigfillset(set) (*(set) = ~(sigset_t)0, 0)
#define sigismember(set, signo) ((*(set) & __cerise_sigbit(signo)) != 0)
#endif
