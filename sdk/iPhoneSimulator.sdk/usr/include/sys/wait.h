/* cerise: <sys/wait.h> (POSIX). */
#ifndef _CERISE_SYS_WAIT_H_
#define _CERISE_SYS_WAIT_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#include <sys/signal.h>

typedef enum { P_ALL, P_PID, P_PGID } idtype_t;
#ifndef _CERISE_ID_T
#define _CERISE_ID_T
typedef __id_t id_t;
#endif

#define WNOHANG 1
#define WUNTRACED 2
#define WCONTINUED 16
#define WEXITED 4
#define WSTOPPED 8
#define WNOWAIT 32

#define _W_INT(w) ((int)(w))
#define WCOREFLAG 0200
#define _WSTATUS(x) (_W_INT(x) & 0177)
#define _WSTOPPED 0177
#define WEXITSTATUS(x) ((_W_INT(x) >> 8) & 0x000000ff)
#define WSTOPSIG(x) (_W_INT(x) >> 8)
#define WIFCONTINUED(x) (_WSTATUS(x) == _WSTOPPED && WSTOPSIG(x) == 0x13)
#define WIFSTOPPED(x) (_WSTATUS(x) == _WSTOPPED && WSTOPSIG(x) != 0x13)
#define WIFEXITED(x) (_WSTATUS(x) == 0)
#define WIFSIGNALED(x) (_WSTATUS(x) != _WSTOPPED && _WSTATUS(x) != 0)
#define WTERMSIG(x) (_WSTATUS(x))
#define WCOREDUMP(x) (_W_INT(x) & WCOREFLAG)
#define W_EXITCODE(ret, sig) ((ret) << 8 | (sig))
#define W_STOPCODE(sig) ((sig) << 8 | _WSTOPPED)

struct rusage;
__BEGIN_DECLS
pid_t wait(int *);
pid_t waitpid(pid_t, int *, int);
int waitid(idtype_t, id_t, siginfo_t *, int);
pid_t wait3(int *, int, struct rusage *);
pid_t wait4(pid_t, int *, int, struct rusage *);
__END_DECLS
#endif
