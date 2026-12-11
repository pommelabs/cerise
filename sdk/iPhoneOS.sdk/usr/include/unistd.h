/* cerise: <unistd.h> (POSIX). */
#ifndef _CERISE_UNISTD_H_
#define _CERISE_UNISTD_H_
#include <sys/cdefs.h>
#define __need_size_t
#include <stddef.h>
#include <sys/types.h>
#define __need_NULL
#include <stddef.h>
#include <sys/select.h>

#define R_OK 4
#define W_OK 2
#define X_OK 1
#define F_OK 0
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#define SEEK_HOLE 3
#define SEEK_DATA 4
#define STDIN_FILENO 0
#define STDOUT_FILENO 1
#define STDERR_FILENO 2
#define F_ULOCK 0
#define F_LOCK 1
#define F_TLOCK 2
#define F_TEST 3
#define _POSIX_VERSION 0x30db0L
#define _POSIX2_VERSION 0x30db0L
#define _XOPEN_VERSION 600
#define _POSIX_THREADS 0x30db0L
#define _POSIX_TIMERS (-1)
#define _POSIX_MONOTONIC_CLOCK (-1)
#define _POSIX_SEMAPHORES (-1)
#define _POSIX_SPAWN 0x30db0L
#define _POSIX_READER_WRITER_LOCKS 0x30db0L
#define _POSIX_THREAD_SAFE_FUNCTIONS 0x30db0L
#define _POSIX_MAPPED_FILES 0x30db0L
#define _POSIX_FSYNC 0x30db0L
#define _POSIX_TIMEOUTS (-1)
#define _POSIX_CLOCK_SELECTION (-1)
#define _POSIX_SPIN_LOCKS (-1)
#define _POSIX_BARRIERS (-1)
#define _SC_ARG_MAX 1
#define _SC_CHILD_MAX 2
#define _SC_CLK_TCK 3
#define _SC_NGROUPS_MAX 4
#define _SC_OPEN_MAX 5
#define _SC_JOB_CONTROL 6
#define _SC_SAVED_IDS 7
#define _SC_VERSION 8
#define _SC_BC_BASE_MAX 9
#define _SC_BC_DIM_MAX 10
#define _SC_BC_SCALE_MAX 11
#define _SC_BC_STRING_MAX 12
#define _SC_COLL_WEIGHTS_MAX 13
#define _SC_EXPR_NEST_MAX 14
#define _SC_LINE_MAX 15
#define _SC_RE_DUP_MAX 16
#define _SC_2_VERSION 17
#define _SC_STREAM_MAX 26
#define _SC_TZNAME_MAX 27
#define _SC_PAGESIZE 29
#define _SC_PAGE_SIZE 29
#define _SC_NPROCESSORS_CONF 57
#define _SC_NPROCESSORS_ONLN 58
#define _SC_PHYS_PAGES 200
#define _SC_IOV_MAX 56
#define _SC_GETGR_R_SIZE_MAX 70
#define _SC_GETPW_R_SIZE_MAX 71
#define _SC_LOGIN_NAME_MAX 73
#define _SC_HOST_NAME_MAX 72
#define _SC_THREAD_STACK_MIN 93
#define _SC_THREAD_KEYS_MAX 86
#define _SC_THREAD_THREADS_MAX 94
#define _SC_TTY_NAME_MAX 101
#define _SC_SYMLOOP_MAX 120
#define _SC_MONOTONIC_CLOCK 74
#define _SC_THREADS 96
#define _SC_THREAD_SAFE_FUNCTIONS 91
#define _SC_TIMERS 41
#define _SC_SEM_NSEMS_MAX 49
#define _SC_SIGQUEUE_MAX 51
#define _SC_DELAYTIMER_MAX 45
#define _SC_RTSIG_MAX 48
#define _SC_ATEXIT_MAX 107
#define _SC_SPAWN 79
#define _PC_LINK_MAX 1
#define _PC_MAX_CANON 2
#define _PC_MAX_INPUT 3
#define _PC_NAME_MAX 4
#define _PC_PATH_MAX 5
#define _PC_PIPE_BUF 6
#define _PC_CHOWN_RESTRICTED 7
#define _PC_NO_TRUNC 8
#define _PC_VDISABLE 9
#define _PC_FILESIZEBITS 18
#define _PC_XATTR_SIZE_BITS 26
#define _PC_MIN_HOLE_SIZE 27
#define _CS_PATH 1
#define _CS_DARWIN_USER_DIR 0x10000
#define _CS_DARWIN_USER_TEMP_DIR 0x10001
#define _CS_DARWIN_USER_CACHE_DIR 0x10002
#define _POSIX_THREAD_ATTR_STACKADDR 200112L
#define _POSIX_THREAD_ATTR_STACKSIZE 200112L

__BEGIN_DECLS
extern char **environ;
extern char *optarg;
extern int optind, opterr, optopt, optreset;

void _exit(int) __dead2;
int access(const char *, int);
unsigned int alarm(unsigned int);
int chdir(const char *);
int chown(const char *, uid_t, gid_t);
int close(int);
size_t confstr(int, char *, size_t);
char *crypt(const char *, const char *);
int dup(int);
int dup2(int, int);
/* iOS 27: dup2 with flags (O_CLOEXEC). */
int dup3(int, int, int);
void encrypt(char *, int);
int execl(const char *, const char *, ...);
int execle(const char *, const char *, ...);
int execlp(const char *, const char *, ...);
int execv(const char *, char *const *);
int execve(const char *, char *const *, char *const *);
int execvp(const char *, char *const *);
int execvP(const char *, const char *, char *const *);
int faccessat(int, const char *, int, int);
int fchdir(int);
int fchown(int, uid_t, gid_t);
int fchownat(int, const char *, uid_t, gid_t, int);
pid_t fork(void);
long fpathconf(int, int);
int fsync(int);
int fdatasync(int);
int ftruncate(int, off_t);
char *getcwd(char *, size_t);
gid_t getegid(void);
uid_t geteuid(void);
gid_t getgid(void);
int getgroups(int, gid_t[]);
long gethostid(void);
int gethostname(char *, size_t);
char *getlogin(void);
int getlogin_r(char *, size_t);
int getopt(int, char *const[], const char *);
pid_t getpgid(pid_t);
pid_t getpgrp(void);
pid_t getpid(void);
pid_t getppid(void);
pid_t getsid(pid_t);
uid_t getuid(void);
char *getwd(char *);
int isatty(int);
int lchown(const char *, uid_t, gid_t);
int link(const char *, const char *);
int linkat(int, const char *, int, const char *, int);
int lockf(int, int, off_t);
off_t lseek(int, off_t, int);
int nice(int);
long pathconf(const char *, int);
int pause(void);
int pipe(int[2]);
/* iOS 27: pipe with flags (O_CLOEXEC, O_NONBLOCK). */
int pipe2(int[2], int);
__ssize_t pread(int, void *, size_t, off_t);
__ssize_t pwrite(int, const void *, size_t, off_t);
__ssize_t read(int, void *, size_t);
__ssize_t readlink(const char *__restrict, char *__restrict, size_t);
__ssize_t readlinkat(int, const char *__restrict, char *__restrict, size_t);
int rmdir(const char *);
int setegid(gid_t);
int seteuid(uid_t);
int setgid(gid_t);
int setpgid(pid_t, pid_t);
pid_t setpgrp(void);
int setregid(gid_t, gid_t);
int setreuid(uid_t, uid_t);
pid_t setsid(void);
int setuid(uid_t);
unsigned int sleep(unsigned int);
void swab(const void *__restrict, void *__restrict, __ssize_t);
int symlink(const char *, const char *);
int symlinkat(const char *, int, const char *);
void sync(void);
long sysconf(int);
pid_t tcgetpgrp(int);
int tcsetpgrp(int, pid_t);
int truncate(const char *, off_t);
char *ttyname(int);
int ttyname_r(int, char *, size_t);
useconds_t ualarm(useconds_t, useconds_t);
int unlink(const char *);
int unlinkat(int, const char *, int);
int usleep(useconds_t);
pid_t vfork(void);
__ssize_t write(int, const void *, size_t);

/* BSD */
int getdtablesize(void);
int getpagesize(void) __pure2;
void *sbrk(int);
char *getusershell(void);
void setusershell(void);
void endusershell(void);
int getdomainname(char *, int);
int setdomainname(const char *, int);
int getgrouplist(const char *, int, int *, int *);
int gethostuuid(unsigned char[16], const struct timespec *);
mode_t getmode(const void *, mode_t);
int getpeereid(int, uid_t *, gid_t *);
int getsgroups_np(int *, unsigned char[16]);
int getwgroups_np(int *, unsigned char[16]);
int initgroups(const char *, int);
int issetugid(void);
char *mkdtemp(char *);
int mknod(const char *, mode_t, dev_t);
int mkpath_np(const char *, mode_t);
int mkstemp(char *);
int mkstemps(char *, int);
char *mktemp(char *);
int nfssvc(int, void *);
int profil(char *, size_t, unsigned long, unsigned int);
int pthread_setugid_np(uid_t, gid_t);
int pthread_getugid_np(uid_t *, gid_t *);
int rcmd(char **, int, const char *, const char *, const char *, int *);
int reboot(int);
int revoke(const char *);
int rresvport(int *);
int ruserok(const char *, int, const char *, const char *);
void *setmode(const char *);
int setgroups(int, const gid_t *);
int sethostname(const char *, int);
int setlogin(const char *);
int setrgid(gid_t);
int setruid(uid_t);
int strtofflags(char **, unsigned long *, unsigned long *);
int swapon(const char *);
int ttyslot(void);
int undelete(const char *);
int unwhiteout(const char *);
int getentropy(void *, size_t);
int syscall(int, ...);
__END_DECLS
#endif
