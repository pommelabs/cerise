/* cerise: <stdlib.h> (C17 7.22, POSIX). */
#ifndef _CERISE_STDLIB_H_
#define _CERISE_STDLIB_H_
#include <sys/cdefs.h>
#include <sys/_types.h>
#define __need_size_t
#define __need_wchar_t
#define __need_NULL
#include <stddef.h>
#include <sys/wait.h>
#include <Availability.h>
/* Apple's <stdlib.h> brings in <os/base.h> (its OS_* attribute macros)
   through malloc's headers, and code such as Apple's copyfile relies on it. */
#include <os/base.h>

typedef struct { int quot; int rem; } div_t;
typedef struct { long quot; long rem; } ldiv_t;
typedef struct { long long quot; long long rem; } lldiv_t;

#define EXIT_FAILURE 1
#define EXIT_SUCCESS 0
#define RAND_MAX 0x7fffffff

__BEGIN_DECLS
extern int __mb_cur_max;
int ___mb_cur_max(void);
__END_DECLS
#define MB_CUR_MAX (___mb_cur_max())

__BEGIN_DECLS
void abort(void) __dead2 __cold;
int abs(int) __pure2;
int atexit(void (*)(void));
int at_quick_exit(void (*)(void));
double atof(const char *);
int atoi(const char *);
long atol(const char *);
long long atoll(const char *);
void *bsearch(const void *, const void *, size_t, size_t, int (*)(const void *, const void *));
void *calloc(size_t, size_t) __result_use_check __alloc_size(1, 2);
div_t div(int, int) __pure2;
void exit(int) __dead2;
void free(void *);
char *getenv(const char *);
long labs(long) __pure2;
ldiv_t ldiv(long, long) __pure2;
long long llabs(long long);
lldiv_t lldiv(long long, long long);
void *malloc(size_t) __result_use_check __alloc_size(1);
int mblen(const char *, size_t);
size_t mbstowcs(wchar_t *__restrict, const char *__restrict, size_t);
int mbtowc(wchar_t *__restrict, const char *__restrict, size_t);
void qsort(void *, size_t, size_t, int (*)(const void *, const void *));
void quick_exit(int) __dead2;
int rand(void);
void *realloc(void *, size_t) __result_use_check __alloc_size(2);
void srand(unsigned);
double strtod(const char *__restrict, char **__restrict);
float strtof(const char *__restrict, char **__restrict);
long strtol(const char *__restrict, char **__restrict, int);
long double strtold(const char *, char **);
long long strtoll(const char *__restrict, char **__restrict, int);
unsigned long strtoul(const char *__restrict, char **__restrict, int);
unsigned long long strtoull(const char *__restrict, char **__restrict, int);
int system(const char *) __attribute__((__availability__(ios, unavailable)));
size_t wcstombs(char *__restrict, const wchar_t *__restrict, size_t);
int wctomb(char *, wchar_t);
void _Exit(int) __dead2;
void *aligned_alloc(size_t, size_t) __result_use_check __alloc_size(2);

/* POSIX */
long a64l(const char *);
double drand48(void);
char *ecvt(double, int, int *__restrict, int *__restrict);
double erand48(unsigned short[3]);
char *fcvt(double, int, int *__restrict, int *__restrict);
char *gcvt(double, int, char *);
int getsubopt(char **, char *const *, char **);
int grantpt(int);
char *initstate(unsigned, char *, size_t);
long jrand48(unsigned short[3]);
char *l64a(long);
void lcong48(unsigned short[7]);
long lrand48(void);
char *mktemp(char *);
int mkstemp(char *);
long mrand48(void);
long nrand48(unsigned short[3]);
int posix_openpt(int);
char *ptsname(int);
int ptsname_r(int, char *, size_t);
int putenv(char *);
long random(void);
int rand_r(unsigned *);
char *realpath(const char *__restrict, char *__restrict) __asm("_realpath$DARWIN_EXTSN");
unsigned short *seed48(unsigned short[3]);
int setenv(const char *, const char *, int);
void setkey(const char *);
char *setstate(const char *);
void srand48(long);
void srandom(unsigned);
int unlockpt(int);
int unsetenv(const char *);
int posix_memalign(void **, size_t, size_t);
int mkostemp(char *, int);
int mkostemps(char *, int, int);
int mkstemps(char *, int);
char *mkdtemp(char *);

/* BSD */
__uint32_t arc4random(void);
void arc4random_buf(void *, size_t);
__uint32_t arc4random_uniform(__uint32_t);
#if __BLOCKS__
int atexit_b(void (^)(void));
#endif
char *cgetcap(char *, const char *, int);
int daemon(int, int);
char *devname(__dev_t, __mode_t);
char *devname_r(__dev_t, __mode_t, char *, int);
char *getbsize(int *, long *);
int getloadavg(double[], int);
const char *getprogname(void);
void setprogname(const char *);
int heapsort(void *, size_t, size_t, int (*)(const void *, const void *));
int mergesort(void *, size_t, size_t, int (*)(const void *, const void *));
void psort(void *, size_t, size_t, int (*)(const void *, const void *));
void qsort_r(void *, size_t, size_t, void *, int (*)(void *, const void *, const void *));
#ifdef __BLOCKS__
void qsort_b(void *, size_t, size_t, int (^)(const void *, const void *));
int heapsort_b(void *, size_t, size_t, int (^)(const void *, const void *));
int mergesort_b(void *, size_t, size_t, int (^)(const void *, const void *));
#endif
int radixsort(const unsigned char **, int, const unsigned char *, unsigned);
int sradixsort(const unsigned char **, int, const unsigned char *, unsigned);
void sranddev(void);
void srandomdev(void);
void *reallocf(void *, size_t) __alloc_size(2);
long long strtonum(const char *, long long, long long, const char **);
long long strtoq(const char *, char **, int);
unsigned long long strtouq(const char *, char **, int);
void *valloc(size_t) __alloc_size(1);
__END_DECLS
#endif
