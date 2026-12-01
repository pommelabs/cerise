/* cerise: <sys/resource.h> (POSIX). */
#ifndef _CERISE_SYS_RESOURCE_H_
#define _CERISE_SYS_RESOURCE_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#include <sys/_timespec.h>

typedef __uint64_t rlim_t;
#ifndef _CERISE_ID_T
#define _CERISE_ID_T
typedef __id_t id_t;
#endif

struct rlimit {
	rlim_t rlim_cur;
	rlim_t rlim_max;
};
struct rusage {
	struct timeval ru_utime;
	struct timeval ru_stime;
	long ru_maxrss;
	long ru_ixrss;
	long ru_idrss;
	long ru_isrss;
	long ru_minflt;
	long ru_majflt;
	long ru_nswap;
	long ru_inblock;
	long ru_oublock;
	long ru_msgsnd;
	long ru_msgrcv;
	long ru_nsignals;
	long ru_nvcsw;
	long ru_nivcsw;
};
#define ru_first ru_ixrss
#define ru_last ru_nivcsw

#define RLIMIT_CPU 0
#define RLIMIT_FSIZE 1
#define RLIMIT_DATA 2
#define RLIMIT_STACK 3
#define RLIMIT_CORE 4
#define RLIMIT_AS 5
#define RLIMIT_RSS 5
#define RLIMIT_MEMLOCK 6
#define RLIMIT_NPROC 7
#define RLIMIT_NOFILE 8
#define RLIM_NLIMITS 9
#define RLIM_INFINITY 0x7fffffffffffffffULL
#define RLIM_SAVED_MAX 0x7fffffffffffffffULL
#define RLIM_SAVED_CUR 0x7fffffffffffffffULL
#define RUSAGE_SELF 0
#define RUSAGE_CHILDREN (-1)
#define PRIO_PROCESS 0
#define PRIO_PGRP 1
#define PRIO_USER 2
#define PRIO_DARWIN_THREAD 3
#define PRIO_DARWIN_PROCESS 4
#define PRIO_DARWIN_BG 0x1000
#define PRIO_MIN (-20)
#define PRIO_MAX 20
#define IOPOL_TYPE_DISK 0
#define IOPOL_SCOPE_PROCESS 0
#define IOPOL_SCOPE_THREAD 1
#define IOPOL_DEFAULT 0
#define IOPOL_IMPORTANT 1
#define IOPOL_THROTTLE 3

__BEGIN_DECLS
int getpriority(int, id_t);
int getiopolicy_np(int, int);
int getrlimit(int, struct rlimit *);
int getrusage(int, struct rusage *);
int setpriority(int, id_t, int);
int setiopolicy_np(int, int, int);
int setrlimit(int, const struct rlimit *);
__END_DECLS
#endif
